use super::*;
use org_harness::{actions::*, tasks::*};

pub async fn verify(sql: Arc<dyn Sql + Send + Sync>) -> Result<()> {
    for case in [
        "verified",
        "edited",
        "rebound",
        "reconnected",
        "unsettled",
        "dismissed",
        "cancelled",
        "failed",
        "revoked",
    ] {
        Box::pin(scenario(sql.clone(), case)).await?;
    }
    Ok(())
}

async fn scenario(sql: Arc<dyn Sql + Send + Sync>, case: &str) -> Result<()> {
    let mut policy = Policy::local()?;
    let owner = PrincipalId::new("owner")?;
    let member = PrincipalId::new("member")?;
    policy.scope = Scope::new(
        OrganizationId::new(format!("wait-{case}"))?,
        owner.clone(),
        ProjectId::new("personal")?,
    );
    let limit = policy.workspace_bytes;
    let mut team = Team::open(sql.clone(), policy.clone(), "owner".into()).await?;
    let directory = OrganizationStore::open(sql.clone(), policy.scope.clone(), limit).await?;
    team.handle(
        &owner,
        Operation::TeamSet {
            revision: directory.load().await?.revision,
            principal: member.clone(),
            membership: Membership::Active {
                project: policy.scope.project().clone(),
                project_access: Access::Read,
                organization_access: Access::Read,
            },
        },
    )
    .await?;
    let created = call(&mut team,&member,json!({"op":"tasks","command":{"command":"create","id":"verify","role":"executive","details":{"title":"Verify release","description":"Check provider evidence","rationale":"Do not infer delivery"}}})).await?;
    let binding: SessionBinding = serde_json::from_value(created["binding"].clone())?;
    let scope = binding.context().scope().clone();
    let id = binding.context().task();
    let tasks = ScopedTasks::open(sql.clone(), scope.clone(), limit).await?;
    let attempts = TaskAttempts::open(sql.clone(), scope.clone(), limit).await?;
    let running = tasks.change(&binding, 1, TaskChange::Start {}, 1).await?;
    let reserved = if case == "unsettled" {
        None
    } else {
        attempts.reserve(&tasks, &running, 1).await?
    };
    let actions = ActionStore::open(sql.clone()).await?.scoped(scope.clone());
    let message = MessageDraft {
        account: binding.context().read_account().clone(),
        destination: Destination::NewMessage {
            recipient: "test@example.test".into(),
        },
        body: "Release".into(),
    };
    let action = ActionId::new("release")?;
    let route = ReadbackRoute {
        scope: scope.clone(),
        account: message.account.clone(),
        connection_revision: Revision::new("current")?,
    };
    let mut other = route.clone();
    other.account = AccountId::new("other")?;
    for (installed, visible) in [
        (None, false),
        (Some(other), false),
        (Some(route.clone()), true),
    ] {
        use nanocode_tool_host::Tool;
        let tools = TaskTools::new(binding.clone(), tasks.clone(), limit)?
            .with_readback(installed)
            .into_tools();
        assert_eq!(
            tools
                .iter()
                .any(|t| t.definition().name() == "wait_for_current_task_action"),
            visible
        );
    }
    for (key, session, task, account) in [
        (
            "wrong-session",
            SessionId::new("other")?,
            id.clone(),
            message.account.clone(),
        ),
        (
            "wrong-task",
            binding.session().clone(),
            TaskId::new("other")?,
            message.account.clone(),
        ),
        (
            "wrong-account",
            binding.session().clone(),
            id.clone(),
            AccountId::new("other")?,
        ),
    ] {
        let draft = actions
            .prepare(
                ActionId::new(key)?,
                session,
                task,
                MessageDraft {
                    account,
                    ..message.clone()
                },
            )
            .await?;
        assert!(
            tasks
                .wait_for_action(&binding, 2, draft.id, 1, &route, limit)
                .await
                .is_err()
        );
    }
    let mut draft = actions
        .prepare(
            action.clone(),
            binding.session().clone(),
            id.clone(),
            message.clone(),
        )
        .await?;
    assert!(
        tasks
            .wait_for_action(&binding, 2, action.clone(), 2, &route, limit)
            .await
            .is_err()
    );
    let waiting = tasks
        .wait_for_action(&binding, 2, action.clone(), 1, &route, limit)
        .await?;
    let log = prepare_task_inbox(sql.clone(), &tasks, &binding, limit).await?;
    assert!(log.pending().await?.is_empty());
    assert!(
        tasks
            .change(
                &binding,
                3,
                TaskChange::Notify {
                    source: RequestId::new("writer")?,
                    event: RequestId::new("verified")?
                },
                2
            )
            .await
            .is_err()
    );
    if case != "verified"
        && let Some(reserved) = &reserved
    {
        let result = if case == "failed" {
            Err("unconfirmed".into())
        } else {
            Ok(())
        };
        attempts.finish(&binding, reserved, result, 2).await?;
    }
    if case == "rebound" {
        actions
            .revise(
                &action,
                1,
                MessageDraft {
                    account: AccountId::new("replacement")?,
                    ..message
                },
            )
            .await?;
        let created = call(&mut team,&member,json!({"op":"tasks","command":{"command":"create","id":"zzz","role":"executive","details":{"title":"Separate task","description":"Check date","rationale":"Independent"}}})).await?;
        let other: SessionBinding = serde_json::from_value(created["binding"].clone())?;
        tasks.change(&other, 1, TaskChange::Start {}, 2).await?;
        tasks
            .change(
                &other,
                2,
                TaskChange::Schedule {
                    id: RequestId::new("future")?,
                    run_at_ms: 4,
                    instruction: "Check status".into(),
                },
                3,
            )
            .await?;
        advance_due_tasks(&tasks, 4).await?;
        assert_eq!(tasks.read(id).await?, waiting);
        assert!(matches!(
            tasks.read(other.context().task()).await?.state(),
            TaskState::Running {
                cause: ResumeCause::FollowupDue { .. }
            }
        ));
        return Ok(());
    }
    if case == "dismissed" {
        actions
            .dismiss(&action, 1, "No longer needed".into())
            .await?;
        advance_due_tasks(&tasks, 3).await?;
        assert_eq!(tasks.read(id).await?, waiting);
        tasks
            .change(
                &binding,
                3,
                TaskChange::Followup {
                    message: "Reconsider next step".into(),
                },
                4,
            )
            .await?;
        return Ok(());
    }
    if case == "edited" {
        draft = actions.revise(&action, 1, message.clone()).await?;
    }
    let authority = AccountAuthority {
        scope: scope.clone(),
        account: message.account.clone(),
        connection_revision: Revision::new(if case == "reconnected" {
            "other"
        } else {
            "current"
        })?,
        expires_at_ms: 100,
        send_enabled: true,
    };
    let preview = actions
        .writer_preview(&action, draft.revision, &authority, 3)
        .await?;
    let approved = actions.approve_preview(&preview, &authority, 4, 50).await?;
    let attempt = RequestId::new("only-dispatch")?;
    let ticket = actions
        .claim(&action, approved.revision, &authority, 5, attempt.clone())
        .await?;
    let unknown = actions
        .finish(ticket, ProviderOutcome::Unknown("No response".into()))
        .await?;
    advance_due_tasks(&tasks, 6).await?;
    assert_eq!(tasks.read(id).await?, waiting);
    assert!(
        actions
            .claim(&action, unknown.revision, &authority, 6, attempt.clone())
            .await
            .is_err()
    );
    let receipt = ProviderReceipt {
        attempt,
        provider_id: "remote".into(),
        account: message.account.clone(),
        payload_digest: preview.payload_digest,
        accepted_at_ms: 7,
    };
    let accepted = actions
        .reconcile(
            &action,
            unknown.revision,
            ProviderOutcome::Accepted(receipt),
        )
        .await?;
    advance_due_tasks(&tasks, 8).await?;
    assert_eq!(tasks.read(id).await?, waiting);
    let result = Readback {
        provider_id: "remote".into(),
        message,
        observed_at_ms: 9,
    };
    let mut wrong = result.clone();
    wrong.message.body.push('!');
    let rev = accepted.revision;
    let rebound = Revision::new("post-acceptance-reconnect")?;
    assert!(
        team.action_readback(&member, &action, rev, &rebound, result.clone())
            .await
            .is_err()
    );
    assert_eq!(actions.read(&action).await?, accepted);
    assert!(
        team.action_readback(&member, &action, rev, &authority.connection_revision, wrong)
            .await
            .is_err()
    );
    assert!(
        team.action_readback(
            &owner,
            &action,
            rev,
            &authority.connection_revision,
            result.clone()
        )
        .await
        .is_err()
    );
    if case == "revoked" {
        team.handle(
            &owner,
            Operation::TeamSet {
                revision: directory.load().await?.revision,
                principal: member.clone(),
                membership: Membership::Revoked,
            },
        )
        .await?;
        assert!(
            team.action_readback(
                &member,
                &action,
                rev,
                &authority.connection_revision,
                result
            )
            .await
            .is_err()
        );
        assert!(
            call(
                &mut team,
                &member,
                json!({"op":"tasks","command":{"command":"tick"}})
            )
            .await
            .is_err()
        );
        assert_eq!(actions.read(&action).await?, accepted);
        return Ok(());
    }
    assert_eq!(
        team.action_readback(
            &member,
            &action,
            rev,
            &authority.connection_revision,
            result.clone()
        )
        .await?["duplicate"],
        false
    );
    assert_eq!(
        team.action_readback(
            &member,
            &action,
            rev,
            &authority.connection_revision,
            result
        )
        .await?["duplicate"],
        true
    );
    if case == "cancelled" {
        tasks
            .change(
                &binding,
                3,
                TaskChange::Cancel {
                    reason: "Stop".into(),
                },
                10,
            )
            .await?;
    }
    advance_due_tasks(&tasks, 11).await?;
    assert!(tasks.pending_events(&binding).await?.is_empty());
    if case != "verified" {
        assert_eq!(
            tasks.read(id).await?.state().terminal(),
            case == "cancelled"
        );
        return Ok(());
    }
    assert_eq!(tasks.read(id).await?, waiting);
    attempts
        .finish(&binding, &reserved.unwrap(), Ok(()), 12)
        .await?;
    advance_due_tasks(&tasks, 13).await?;
    assert!(tasks.resume_verified_action(&waiting).await.is_err());
    let event = tasks.event_at(&binding, 4).await?;
    assert!(
        matches!(event.cause,ResumeCause::ActionVerified{verified_revision,..} if verified_revision==rev+1)
    );
    let enqueued = enqueue_task_event(&tasks, &binding, &event, &log).await?;
    assert!(!enqueued.already_admitted);
    assert_eq!(tasks.pending_events(&binding).await?, vec![event]);
    drop(log);
    drop(team);
    let mut restarted = Team::open(sql.clone(), policy, "restart".into()).await?;
    let tick = json!({"op":"tasks","command":{"command":"tick"}});
    let page = call(&mut restarted, &member, tick.clone()).await?;
    assert_eq!(page[0]["inbox"].as_array().unwrap().len(), 1);
    assert!(
        page[0]["inbox"]
            .to_string()
            .contains(enqueued.request.as_str())
    );
    assert_eq!(call(&mut restarted, &member, tick).await?, page);
    assert!(tasks.pending_events(&binding).await?.is_empty());
    assert!(matches!(
        tasks.read(id).await?.state(),
        TaskState::Running { .. }
    ));
    tasks
        .change(
            &binding,
            4,
            TaskChange::Cancel {
                reason: "Withdraw".into(),
            },
            14,
        )
        .await?;
    assert!(
        prepare_task_inbox(sql, &tasks, &binding, limit)
            .await?
            .pending()
            .await?
            .is_empty()
    );
    Ok(())
}
