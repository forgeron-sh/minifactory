//! MCP at `/p/<slug>/mcp` (DEC-0105): the streamable HTTP transport, answering each POST
//! with one JSON message. The server keeps no MCP session, so a request is judged alone
//! with its own token, exactly as an HTTP or a WebSocket request is.
//!
//! The tools are the protocol's own (`minifactory_protocol::TOOLS`): a call becomes a
//! `Command` or a `Query` and goes through the same project and the same writer, so the
//! rules of the model and of the tokens (DEC-0010) hold here without a second copy.

use std::sync::Arc;

use minifactory_protocol::{Call, Query, Refusal, TOOLS};
use serde_json::{Value, json};

use crate::project::Project;
use crate::writer::{Caller, Done, Work};

/// The revisions of the MCP specification this endpoint speaks, newest first.
const REVISIONS: [&str; 3] = ["2025-06-18", "2025-03-26", "2024-11-05"];

const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

fn error(id: Value, code: i64, message: impl Into<String>) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message.into() } })
}

fn result(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

fn tools_list() -> Value {
    let tools: Vec<Value> = TOOLS
        .iter()
        .map(|tool| {
            json!({
                "name": tool.name,
                "description": tool.description,
                "inputSchema": { "type": "object" },
                "annotations": { "readOnlyHint": !tool.writes },
            })
        })
        .collect();
    json!({ "tools": tools })
}

/// A tool's answer: its JSON as text, flagged when the call was refused.
fn content(value: &impl serde::Serialize, is_error: bool) -> Value {
    let (text, is_error) = match serde_json::to_string(value) {
        Ok(text) => (text, is_error),
        Err(err) => (err.to_string(), true),
    };
    json!({ "content": [{ "type": "text", "text": text }], "isError": is_error })
}

fn done(done: Done) -> Value {
    match done {
        Done::Written(written) | Done::Replayed(written) => content(&written, false),
        Done::Allocated(allocated) => content(&allocated, false),
        Done::Saved(saved) => content(&saved, false),
        Done::Files(files) => content(&files.answer, false),
        Done::Logged { bytes } => content(&json!({ "bytes": bytes }), false),
        Done::Imported { accepted } => content(&json!({ "accepted": accepted }), false),
        Done::Leased { lease, .. } => content(&lease, false),
        Done::Claimed { taken, .. } => content(&taken.map(|taken| taken.job), false),
        Done::Expired(_) => content(&json!({}), false),
        Done::Released(released) => content(&released, false),
    }
}

async fn query(project: &Project, query: Query) -> Result<Value, Refusal> {
    Ok(match query {
        Query::Entity { id } => {
            let found = project
                .entity(id)
                .await?
                .ok_or_else(|| Refusal::not_found(format!("{id} does not exist")))?;
            content(&found, false)
        }
        Query::Entities { kind } => content(&project.entities(kind).await?, false),
        Query::History { id } => content(&project.history(id).await?, false),
        Query::Settings => content(&project.settings().await?, false),
        Query::SyncId => content(
            &minifactory_protocol::SyncId {
                sync_id: project.sync_id().await?,
            },
            false,
        ),
    })
}

async fn call_tool(project: &Arc<Project>, caller: Caller, params: Value) -> Result<Value, Value> {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return Err(json!("tools/call needs a tool name"));
    };
    let arguments = params.get("arguments").cloned();
    let call = match Call::parse(name, arguments) {
        None => return Err(json!(format!("{name:?} is no tool"))),
        Some(Err(message)) => {
            return Ok(content(
                &Refusal::bad_request(format!("the arguments of {name}: {message}")),
                true,
            ));
        }
        Some(Ok(call)) => call,
    };
    let answer = match call {
        Call::Command(command) => project
            .write(caller, Work::Command(*command))
            .await
            .map(done),
        Call::Query(wanted) => query(project, wanted).await,
    };
    Ok(answer.unwrap_or_else(|refusal| content(&refusal, true)))
}

/// Answers one JSON-RPC message. A batch is refused as an invalid request, as the
/// 2025-06-18 revision removed batches and no tool here needs one. `None` for a notification, which has no answer.
pub async fn handle(project: &Arc<Project>, caller: Caller, body: &[u8]) -> Option<Value> {
    let message: Value = match serde_json::from_slice(body) {
        Ok(message) => message,
        Err(err) => return Some(error(Value::Null, PARSE_ERROR, err.to_string())),
    };
    let Some(method) = message.get("method").and_then(Value::as_str) else {
        // A response to a request the server never sends.
        return message
            .get("id")
            .is_none()
            .then(|| error(Value::Null, INVALID_REQUEST, "expected a request"));
    };
    let id = message.get("id").cloned()?;
    let params = message.get("params").cloned().unwrap_or(Value::Null);
    Some(match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(Value::as_str);
            let revision = REVISIONS
                .iter()
                .find(|revision| Some(**revision) == asked)
                .unwrap_or(&REVISIONS[0]);
            result(
                id,
                json!({
                    "protocolVersion": revision,
                    "capabilities": { "tools": { "listChanged": false } },
                    "serverInfo": { "name": "minifactory", "version": env!("CARGO_PKG_VERSION") },
                }),
            )
        }
        "ping" => result(id, json!({})),
        "tools/list" => result(id, tools_list()),
        "tools/call" => match call_tool(project, caller, params).await {
            Ok(answer) => result(id, answer),
            Err(message) => error(id, INVALID_PARAMS, message.as_str().unwrap_or_default()),
        },
        other => error(id, METHOD_NOT_FOUND, format!("no method {other:?}")),
    })
}
