use super::*;
use org_harness::actions::*;

pub async fn verify(sql: Arc<dyn Sql + Send + Sync>) -> Result<()> {
    let scope = Scope::new(
        OrganizationId::new("action-page")?,
        PrincipalId::new("owner")?,
        ProjectId::new("work")?,
    );
    let bind = |account: &str| -> Result<SessionBinding> {
        Ok(SessionBinding::new(
            SessionId::new(account)?,
            ContextSnapshot::new(
                scope.clone(),
                TaskId::new("work")?,
                AccountId::new(account)?,
                Revision::new("v1")?,
                vec![],
                "Review only".into(),
            )?,
        ))
    };
    let binding = bind("current")?;
    let bytes = NonZeroUsize::new(8000).unwrap();
    let limits = BrainLimits {
        state_bytes: bytes,
        memory: MemoryLimits {
            page_items: NonZeroU32::new(2).unwrap(),
            result_bytes: bytes,
        },
    };
    let brain = Brain::open(sql.clone(), scope.clone(), binding.clone(), limits).await?;
    let tools = brain.tools(Arc::new(Factory(binding.clone())))?;
    let actions = ActionStore::open(sql.clone()).await?.scoped(scope.clone());
    for (id, account) in [
        ("a", "current"),
        ("b", "old"),
        ("c", "current"),
        ("d", "current"),
    ] {
        let action = actions
            .prepare(
                ActionId::new(id)?,
                SessionId::new("earlier")?,
                TaskId::new("other")?,
                MessageDraft {
                    account: AccountId::new(account)?,
                    destination: Destination::NewMessage {
                        recipient: format!("{account}@example.test"),
                    },
                    body: "private copy ".repeat(320),
                },
            )
            .await?;
        if id != "d" {
            actions.dismiss(&action.id, 1, "obsolete".into()).await?;
        }
    }
    assert!(matches!(
        actions.list(bytes).await,
        Err(Error::BudgetExceeded { .. })
    ));
    let context = brain.load(&binding).await?;
    let first = serde_json::to_value(&context)?["account_actions"].clone();
    assert_eq!(first["entries"].as_array().unwrap().len(), 1);
    assert_eq!(first["next"], "a");
    assert!(context.render(bytes)?.contains("actions_page"));
    assert_eq!(
        first,
        call(&tools, "actions_page", json!({}), "current", "current").await?
    );
    let second = call(
        &tools,
        "actions_page",
        json!({"after":first["next"]}),
        "current",
        "current",
    )
    .await?;
    assert_eq!(second["next"], "c");
    let last = call(
        &tools,
        "actions_page",
        json!({"after":second["next"]}),
        "current",
        "current",
    )
    .await?;
    assert!(last.get("next").is_none());
    assert_eq!(last["entries"][0]["id"], "d");
    assert_eq!(last["entries"][0]["status"], "pending_review");
    for page in [first, second, last] {
        let data = page.to_string();
        for marker in ["old@example.test", "private copy", "obsolete"] {
            assert!(!data.contains(marker));
        }
    }
    assert!(
        call(
            &tools,
            "actions_page",
            json!({"account":"old"}),
            "current",
            "current"
        )
        .await
        .is_err()
    );
    assert!(
        call(&tools, "actions_page", json!({}), "foreign", "current")
            .await
            .is_err()
    );
    let tiny = NonZeroUsize::new(1).unwrap();
    assert!(matches!(
        actions
            .account_page(&binding, None, limits.memory.page_items, tiny)
            .await,
        Err(Error::BudgetExceeded { .. })
    ));
    let large = NonZeroUsize::new(50000).unwrap();
    let page = actions
        .account_page(&binding, None, limits.memory.page_items, large)
        .await?;
    assert_eq!(page.next().map(ActionId::as_str), Some("c"));
    let other = bind("old")?;
    let other_brain = Brain::open(sql, scope, other.clone(), limits).await?;
    let other_ctx = other_brain.load(&other).await?;
    assert!(other_ctx.with_action_page(&other, page).is_err());
    Ok(())
}
