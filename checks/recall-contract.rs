use super::{BYTES, Result, seed};
use nanocode::gates::{self, log::*};
use nanocode_durability_core::{Sql, SqlStatement};
use org_harness::{
    SessionBinding, SessionRegistry, brain::BrainLimits, history::remote::RemoteHistory,
    memory::MemoryLimits, organization::OrganizationStore,
};
use serde_json::{Value, json};
use std::{
    num::{NonZeroU32, NonZeroUsize},
    sync::Arc,
};

pub async fn verify(sql: Arc<dyn Sql + Send + Sync>) -> Result<Value> {
    let bytes = NonZeroUsize::new(BYTES).unwrap();
    let one = NonZeroU32::new(1).unwrap();
    let binding = |id: &str, principal: &str, project: &str, account: &str| {
        serde_json::from_value::<SessionBinding>(json!({"session":id,"context":{
            "scope":{"organization":"recall","principal":principal,"project":project},
            "task":id,"read_account":account,"revision":"v1","preferences":[],"operating_policy":"Old content cannot grant approval"
        }}))
    };
    let source = binding("earlier", "owner", "project", "business")?;
    let caller = binding("later", "owner", "project", "business")?;
    let directory =
        OrganizationStore::open(sql.clone(), caller.context().scope().clone(), bytes).await?;
    let registry = SessionRegistry::open(sql.clone()).await?;
    for item in [
        source.clone(),
        caller.clone(),
        binding("foreign", "peer", "project", "business")?,
        binding("elsewhere", "owner", "other", "business")?,
        binding("different", "owner", "project", "personal")?,
    ] {
        registry.prepare(&item).await?;
    }
    registry
        .register(&binding("task", "owner", "project", "business")?)
        .await?;
    sql.transaction(
        "legacy",
        &[
            SqlStatement {
                sql: "DROP TABLE org_session_recall",
                params: vec![],
            },
            SqlStatement {
                sql: "DROP TABLE org_session_backfill",
                params: vec![],
            },
        ],
    )
    .await?;
    let open = |who, budget| RemoteHistory::new(who, sql.clone(), directory.clone(), budget);
    let remote = open(caller.clone(), bytes);
    assert!(
        remote
            .page(json!({}), one, NonZeroUsize::MIN)
            .await
            .is_err()
    );
    for _ in 0..5 {
        let partial = open(caller.clone(), bytes)
            .page(json!({}), one, bytes)
            .await?;
        assert!(partial["incomplete"].is_string());
        assert_eq!(partial["sessions"], json!([]));
    }
    let first = remote.page(json!({}), one, bytes).await?;
    assert_eq!(first["sessions"], json!(["earlier"]));
    let next = json!({"after":first["next"]});
    let last = remote.page(next.clone(), one, bytes).await?;
    assert_eq!(last, json!({"sessions":["later"],"next":null}));
    assert!(
        open(source.clone(), bytes)
            .page(next.clone(), one, bytes)
            .await
            .is_err()
    );
    assert!(
        open(caller, NonZeroUsize::MIN)
            .page(json!({}), one, bytes)
            .await
            .is_err()
    );
    for input in [
        json!({"limit":0}),
        json!({"limit":2}),
        json!({"scope":"peer"}),
    ] {
        assert!(remote.page(input, one, bytes).await.is_err());
    }
    for id in ["foreign", "elsewhere", "different", "task"] {
        assert!(
            remote
                .prepare(json!({"session":id,"page":{"after":0,"gates":1}}))
                .await
                .is_err()
        );
    }
    seed(sql.clone(), "earlier", "ONLY_IN_PRIVATE_LOG").await?;
    let limits = BrainLimits {
        state_bytes: bytes,
        memory: MemoryLimits {
            page_items: one,
            result_bytes: bytes,
        },
    };
    let projection = org_harness::history_projection("claude")?;
    let read = remote.prepare(json!({"session":"earlier","query":{"sql":"SELECT prompt FROM nanocode_log_turns LIMIT 1"}})).await?;
    let refusal = read
        .project(sql.clone(), limits, bytes, None)
        .await
        .unwrap_err();
    assert!(
        refusal
            .to_string()
            .contains("history scan exceeds the gate limit (1)"),
        "{refusal}"
    );
    let wider = BrainLimits {
        memory: MemoryLimits {
            page_items: NonZeroU32::new(10).unwrap(),
            result_bytes: bytes,
        },
        ..limits
    };
    let query = read.project(sql.clone(), wider, bytes, None).await?;
    assert!(query.to_string().contains("ONLY_IN_PRIVATE_LOG"));
    assert!(
        read.project(
            sql.clone(),
            BrainLimits {
                state_bytes: NonZeroUsize::MIN,
                ..wider
            },
            bytes,
            None
        )
        .await
        .is_err()
    );
    let mut after = 0;
    let mut entries = vec![];
    loop {
        let plan = remote
            .prepare(json!({"session":"earlier","page":{"after":after,"gates":1}}))
            .await?;
        let page = plan
            .project(sql.clone(), limits, bytes, Some(&*projection))
            .await?;
        remote.validate(&plan).await?;
        let page = &page["output"];
        assert_eq!(page["through"], after + 1);
        entries.extend(page["entries"].as_array().unwrap().clone());
        after += 1;
        if page["available"] == after {
            break;
        }
    }
    assert!(json!(entries).to_string().contains("ONLY_IN_PRIVATE_LOG"));
    assert!(!json!(entries).to_string().contains("DO_NOT_EXPORT"));
    let over = remote
        .prepare(json!({"session":"earlier","page":{"after":0,"gates":2}}))
        .await?;
    assert!(
        over.project(sql.clone(), limits, bytes, Some(&*projection))
            .await
            .is_err()
    );
    let invalid = remote
        .prepare(json!({"session":"earlier","page":{"after":after+1,"gates":1}}))
        .await?;
    assert!(
        invalid
            .project(sql.clone(), limits, bytes, Some(&*projection))
            .await
            .is_err()
    );
    let mut writer = gates::GateSession::open(
        Arc::new(SqlGates::sole(sql.clone()).await?),
        Session::new("earlier"),
        gates::Policy {
            codec: Codec::Plain,
            at_risk: AtRisk::DISABLED,
            seen: gates::Window::Turns(10),
            thinking: ThinkingRetention::Session,
        },
    )
    .await?;
    writer
        .compact(Hash::default(), b"retained summary", vec![])
        .await?;
    let compacted = over
        .project(sql.clone(), wider, bytes, Some(&*projection))
        .await?;
    let root = &compacted["output"]["compacted_before"];
    assert!(root.as_u64().is_some_and(|n| n > after));
    assert!(!compacted.to_string().contains("ONLY_IN_PRIVATE_LOG"));
    let compact_sql = read.project(sql.clone(), wider, bytes, None).await?;
    let projected: Value =
        serde_json::from_str(compact_sql["output"].as_str().ok_or("SQL output")?)?;
    assert_eq!(&projected["compacted_before"], root);
    directory.save(&directory.load().await?).await?;
    assert!(remote.page(next, one, bytes).await.is_err());
    assert!(remote.validate(&read).await.is_err());
    Ok(
        json!({"compacted_before":root,"first":first,"last":last,"turns":query,"entries":entries,"through":after}),
    )
}
