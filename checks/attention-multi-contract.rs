use super::*;
use org_harness::evidence::linear;

fn ticket(id: &str, number: u32, state: &str) -> Value {
    json!({"id":id,"identifier":format!("QA-{number}"),"title":"Verify release",
        "url":format!("https://linear.app/acme/issue/QA-{number}/private-slug"),"team":{"id":"qa"},
        "state":{"type":state},"updatedAt":"2026-01-01T10:00:00Z","description":"NEVER_INCLUDE"})
}

fn response(items: Vec<Value>, next: Option<&str>) -> Value {
    json!({"data":{"viewer":{"id":"viewer"},"team":{"id":"qa","key":"QA","organization":{"id":"co","urlKey":"acme"},
        "issues":{"pageInfo":{"hasNextPage":next.is_some(),"endCursor":next},"nodes":items}}}})
}

fn submit(work: &Value, body: Value) -> Value {
    assert_eq!(work["provider"], "linear");
    assert_eq!(work["query"]["variables"]["team"], "qa");
    assert!(
        !work["query"]["query"]
            .as_str()
            .unwrap()
            .contains("description")
    );
    json!({"op":"linear_page","attempt":work["attempt"],"sweep":work["sweep"],"status":200,"body":body.to_string()})
}

async fn start(f: &Fixture, pages: u32) -> Result<Value> {
    f.run(1,json!({"op":"control","control":{"op":"enable","revision":f.read().await?["revision"],"pin":f.pin,
        "policy":{"attempts":1,"pages":1,"interval_ms":2000,"timeout_ms":5000,"page_items":1,"request_bytes":4200,
          "linear":{"account":"team","pages":pages,"links":[{"github":"I_plan","linear":"plan"}]}}}})).await?;
    let read = f.run(2, json!({"op":"poll"})).await?;
    follow(f, &read["work"], false).await
}

async fn follow(f: &Fixture, work: &Value, closed: bool) -> Result<Value> {
    let mut a = issue("I_plan", 9);
    if closed {
        a["state"] = json!("CLOSED");
    }
    let next = f.run(3, page(work, vec![a], 1, None)).await?;
    Ok(next["work"].clone())
}

async fn pair(f: &Fixture, work: &Value, state: &str) -> Result<Value> {
    let first = f
        .run(
            4,
            submit(
                work,
                response(vec![ticket("plan", 1, state)], Some("cursor")),
            ),
        )
        .await?;
    let next = &first["work"];
    assert_eq!(next["query"]["variables"]["after"], "cursor");
    f.run(
        5,
        submit(next, response(vec![ticket("other", 2, "started")], None)),
    )
    .await
}

fn finish(work: &Value, id: &str) -> Value {
    let decision = json!({"decision":"propose","source_id":id,"details":{
        "title":"Check release","rationale":"Verify","description":"Inspect issue"}});
    json!({"op":"finish","attempt":work["attempt"],"report":{
        "request_id":work["attempt"],"status":"completed","ok":{"message":decision.to_string()}}})
}

async fn reserve(f: &Fixture, work: &Value) -> Result<Value> {
    f.run(
        6,
        json!({"op":"dispatch","attempt":work["attempt"],"bytes":300}),
    )
    .await?;
    assert!(f.run(7, finish(work, "I_plan")).await.is_err());
    let replay = f
        .run(8, json!({"op":"recheck","attempt":work["attempt"]}))
        .await?;
    Ok(replay["work"].clone())
}

pub async fn verify(sql: Arc<dyn Sql + Send + Sync>) -> Result<Value> {
    let (mut f, policy, store, mut catalog) = fixture(sql.clone(), "joint").await?;
    f.host["linear"] = json!({"scope":policy.scope,"account":"team","configuration":"r1",
        "viewer_id":"viewer","organization_id":"co","workspace":"acme","team_id":"qa","team_key":"QA"});
    let source: linear::Source = serde_json::from_value(f.host["linear"].clone())?;
    assert!(start(&f, 1).await.is_err());
    catalog.accounts.push(source.account(&policy.scope)?);
    f.pin = json!(store.replace(Some(1), catalog).await?.pin()?);
    let work = start(&f, 1).await?;
    let quiet = f
        .run(
            4,
            submit(&work, response(vec![ticket("plan", 1, "completed")], None)),
        )
        .await?;
    assert_eq!(quiet["last"]["outcome"], "quiet");
    assert_eq!(
        quiet["coverage"]["combined"]["withheld"][0]["linear_inactive"],
        "completed"
    );
    assert_eq!(quiet["requests"], 0);
    for invalid in [
        json!([]),
        json!({"errors":[{}],"data":{}}),
        json!({"data":null}),
    ] {
        let work = start(&f, 1).await?;
        let rejected = f.run(4, submit(&work, invalid)).await?;
        assert_eq!(rejected["status"], "incomplete");
        assert_eq!(rejected["coverage"], quiet["coverage"]);
    }
    let valid = response(vec![ticket("plan", 1, "started")], None);
    for key in [
        "/data/viewer/id",
        "/data/team/id",
        "/data/team/organization/id",
        "/data/team/issues/nodes/0/team/id",
        "/data/team/issues/nodes/0/state/type",
        "/data/team/issues/nodes/0/url",
        "/data/team/issues/nodes/0/id",
    ] {
        let work = start(&f, 1).await?;
        let mut bad = valid.clone();
        *bad.pointer_mut(key).unwrap() = json!("other");
        let rejected = f.run(4, submit(&work, bad)).await?;
        assert_eq!(rejected["status"], "incomplete");
        assert_eq!(rejected["coverage"], quiet["coverage"]);
    }
    let work = start(&f, 1).await?;
    let more = f
        .run(
            4,
            submit(
                &work,
                response(vec![ticket("plan", 1, "started")], Some("extra")),
            ),
        )
        .await?;
    assert_eq!(more["last"]["reason"], "incomplete_linear_page_budget");
    assert_eq!(more["coverage"], quiet["coverage"]);
    let work = start(&f, 2).await?;
    let ready = pair(&f, &work, "started").await?;
    let infer = &ready["work"];
    assert_eq!(infer["recheck"], true);
    let input: Value = serde_json::from_str(infer["prompt"].as_str().unwrap())?;
    assert_eq!(input["changes"].as_array().unwrap().len(), 2);
    assert_eq!(input["changes"][0]["linked"]["id"], "linear:team:plan");
    assert!(!input.to_string().contains("NEVER_INCLUDE"));
    let replay = reserve(&f, infer).await?;
    let next = follow(&f, &replay, false).await?;
    let stale = pair(&f, &next, "completed").await?;
    assert_eq!(stale["last"]["reason"], "source_changed_during_review");
    assert!(f.run(9, finish(infer, "I_plan")).await.is_err());
    assert_eq!(
        call(&mut f.team, &f.owner, json!({"op":"snapshot"})).await?["tasks"],
        json!([])
    );
    let work = start(&f, 2).await?;
    let ready = pair(&f, &work, "completed").await?;
    let infer = &ready["work"];
    let input: Value = serde_json::from_str(infer["prompt"].as_str().unwrap())?;
    assert_eq!(input["changes"].as_array().unwrap().len(), 1);
    assert_eq!(input["changes"][0]["id"], "linear:team:other");
    let replay = reserve(&f, infer).await?;
    let next = follow(&f, &replay, false).await?;
    let verified = pair(&f, &next, "completed").await?;
    assert_eq!(verified["current"]["stage"], "sources_verified");
    assert!(f.run(9, finish(infer, "I_plan")).await.is_err());
    let result = f.run(10, finish(infer, "linear:team:other")).await?;
    assert_eq!(result["last"]["outcome"], "proposed");
    let snap = call(&mut f.team, &f.owner, json!({"op":"snapshot"})).await?;
    assert_eq!(snap["tasks"][0]["state"]["status"], "recorded");
    assert_eq!(snap["task_attempts"], json!([]));
    assert!(
        snap["tasks"][0]
            .to_string()
            .contains("https://linear.app/acme/issue/QA-2")
    );
    f.team = Team::open_hosted(sql, policy, "reader".into()).await?;
    f.team.automatic_tasks(Some(f.owner.clone()));
    let next = start(&f, 2).await?;
    let unchanged = pair(&f, &next, "completed").await?;
    assert!(unchanged["work"].is_null());
    assert_eq!(unchanged["requests"], 2);
    for pause in [false, true] {
        let work = start(&f, 1).await?;
        let ready = f.run(4, submit(&work, valid.clone())).await?;
        let infer = &ready["work"];
        let replay = reserve(&f, infer).await?;
        let second = follow(&f, &replay, true).await?;
        if pause {
            let revision = f.read().await?["revision"].clone();
            f.run(
                9,
                json!({"op":"control","control":{"op":"pause","revision":revision}}),
            )
            .await?;
            assert!(f.run(10, submit(&second, valid.clone())).await.is_err());
        } else {
            let changed = f.run(9, submit(&second, valid.clone())).await?;
            assert_eq!(changed["last"]["reason"], "source_changed_during_review");
        }
        assert!(f.run(11, finish(infer, "I_plan")).await.is_err());
    }
    let work = start(&f, 1).await?;
    f.host["linear"]["configuration"] = json!("r2");
    assert!(f.run(4, submit(&work, valid)).await.is_err());
    Ok(
        json!({"closed":quiet["coverage"],"changed":stale["last"]["reason"],"unchanged":unchanged["coverage"],"requests":unchanged["requests"]}),
    )
}
