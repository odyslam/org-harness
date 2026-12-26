use crate::SessionBinding;
use nanocode_tool_host::{FunctionHandler, FunctionTool, ToolContext, embedded::HostFuture};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

pub const CONTEXT_TOOL: &str = "org_context";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {}

struct ReadContext(SessionBinding);

impl FunctionHandler for ReadContext {
    fn call<'a>(
        &'a self,
        _name: &'a str,
        input: Value,
        context: ToolContext<'a>,
    ) -> HostFuture<'a, Result<Value, String>> {
        Box::pin(async move {
            self.0
                .check_call(context.session_id())
                .map_err(|error| error.to_string())?;
            serde_json::from_value::<Empty>(input)
                .map_err(|error| format!("invalid context arguments: {error}"))?;
            self.0
                .context()
                .bound_data()
                .map_err(|error| error.to_string())
        })
    }
}

pub fn context_tool(binding: SessionBinding) -> FunctionTool {
    FunctionTool::new(
        CONTEXT_TOOL,
        "Recover missing pinned scope, preferences, procedures and read account. No identity overrides. This snapshot grants no authority or current-source coverage.",
        json!({"type":"object","properties":{},"additionalProperties":false}),
        Arc::new(ReadContext(binding)),
    ).parallel_tool_calls(true)
}
