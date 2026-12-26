use super::{Limits, Request};
use nanocode_workspace_fs::Digest;
use org_harness_runtime::{
    ArtifactId, Error, SessionBinding,
    artifacts::{ArtifactDocument, ArtifactKind, ArtifactWrite, ScopedArtifacts},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::num::NonZeroU64;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reference {
    id: ArtifactId,
    revision: NonZeroU64,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Save {
    path: String,
    id: ArtifactId,
    #[serde(deserialize_with = "serde::Deserialize::deserialize")]
    expected: Option<NonZeroU64>,
    kind: ArtifactKind,
    title: String,
    summary: String,
    evidence: String,
    uncertainty: String,
}

fn invalid(reason: &str) -> Error {
    Error::InvalidInput(reason.into())
}

pub fn requested(input: &Value) -> bool {
    input.get("save").is_some()
        || input["files"]
            .as_array()
            .is_some_and(|files| files.iter().any(|file| file.get("artifact").is_some()))
}

pub async fn stage(
    store: &ScopedArtifacts,
    binding: &SessionBinding,
    limits: Limits,
    mut input: Value,
) -> Result<(Value, Option<Save>), Error> {
    store.authorize(binding)?;
    if input.get("save").is_some_and(|s| !s.is_object()) {
        return Err(invalid("save must be an object"));
    }
    let used = serde_json::to_vec(&input)?.len();
    if used > limits.request_bytes.get() {
        return Err(invalid("workbench request exceeds byte limit"));
    }
    let save: Option<Save> = input
        .as_object_mut()
        .ok_or(Error::InvalidRecord)?
        .remove("save")
        .map(serde_json::from_value)
        .transpose()?;
    if let Some(save) = &save {
        if save.kind == ArtifactKind::Link {
            return Err(invalid("use artifacts_write for a link reference"));
        }
        if save.kind == ArtifactKind::Binary {
            return Err(invalid("no binary output adapter installed"));
        }
        if input["outputs"] != json!([save.path]) {
            return Err(invalid("save requires a single matching output path"));
        }
        if let Some(revision) = save.expected
            && store.read(&save.id, None).await?.info.revision != revision.get()
        {
            return Err(Error::RevisionConflict);
        }
    }
    let mut used = 0usize;
    let files = input
        .get_mut("files")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| invalid("files must be an array"))?;
    if files.len() > limits.paths.get() {
        return Err(invalid("too many scratch paths"));
    }
    for file in files {
        let object = file
            .as_object_mut()
            .ok_or_else(|| invalid("expected file object"))?;
        if let Some(reference) = object.remove("artifact") {
            if !reference.is_object() || object.len() != 1 || !object.contains_key("path") {
                return Err(invalid("use path and exactly one of artifact or body"));
            }
            let reference: Reference = serde_json::from_value(reference)?;
            let artifact = store
                .read(&reference.id, Some(reference.revision.get()))
                .await?;
            if artifact.info.kind == ArtifactKind::Binary {
                return Err(invalid("binary staging requires a byte-capable hand"));
            }
            used = used
                .checked_add(artifact.info.bytes)
                .ok_or(Error::InvalidRecord)?;
            if used > limits.request_bytes.get()
                || artifact.info.bytes as u64 > limits.file_bytes.get()
            {
                return Err(invalid("staged files exceed workbench byte limits"));
            }
            object.insert("body".into(), Value::String(artifact.document.body));
        }
    }
    let request: Request = serde_json::from_value(input.clone())?;
    request.validate(limits).map_err(Error::InvalidInput)?;
    if serde_json::to_vec(&input)?.len() > limits.request_bytes.get() {
        return Err(invalid("expanded workbench request exceeds byte limit"));
    }
    Ok((input, save))
}

impl Save {
    pub async fn finish(
        self,
        store: &ScopedArtifacts,
        binding: &SessionBinding,
        limits: Limits,
        result: Value,
    ) -> Result<Value, Error> {
        store.authorize(binding)?;
        if serde_json::to_vec(&result)?.len() > limits.result_bytes.get() {
            return Err(invalid("workbench result exceeds byte limit"));
        }
        if result["completion"] != "complete"
            || result["exit_code"] != 0
            || result["reason"] != "exited"
            || result["output_truncated"] != false
            || result["missing_outputs"] != json!([])
            || result["scratch_discarded"] != true
        {
            return Err(invalid("incomplete computation, no artifact saved"));
        }
        let [file] = result["files"]
            .as_array()
            .ok_or(Error::InvalidRecord)?
            .as_slice()
        else {
            return Err(invalid("expected one output file"));
        };
        let body = file["body"].as_str().ok_or(Error::InvalidRecord)?;
        if file["path"] != self.path
            || file["bytes"] != body.len()
            || body.len() as u64 > limits.file_bytes.get()
            || file["sha256"] != Digest::of(body.as_bytes()).hex()
        {
            return Err(invalid("output path, length or SHA-256 did not match"));
        }
        let write = ArtifactWrite {
            id: self.id,
            expected: self.expected.map(NonZeroU64::get),
            document: ArtifactDocument {
                title: self.title,
                summary: self.summary,
                kind: self.kind,
                body: body.to_owned(),
                evidence: self.evidence,
                uncertainty: self.uncertainty,
            },
        };
        let now =
            i64::try_from(nanocode_platform::unix_millis()).map_err(|_| Error::InvalidRecord)?;
        let saved = store.write(binding, write, now).await?;
        let result = json!({"completion":"complete","exit_code":0,"reason":"exited","output_truncated":false,"scratch_discarded":true,
            "files":[{"path":self.path,"bytes":saved.bytes,"sha256":file["sha256"]}],"saved":saved});

        if serde_json::to_vec(&result)?.len() > limits.result_bytes.get() {
            return Err(invalid(
                "artifact saved, receipt exceeds budget. Inspect the stored revision before continuing",
            ));
        }
        Ok(result)
    }
}
