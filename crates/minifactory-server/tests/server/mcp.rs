//! MIS-0171: MCP at `/p/<slug>/mcp`, driven as a client does, one JSON-RPC message per
//! POST, against a server started in the test process.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use minifactory_model::{DecisionEvent, DecisionId, EntityId};
use minifactory_protocol::{
    Append, ClientMessage, Create, Definition, Event, Numbering, Refusal, ServerMessage, SyncGroup,
    TOOLS, TokenKind, Written,
};
use minifactory_server::Server;
use serde_json::{Value, json};
use tempfile::TempDir;
use tungstenite::client::IntoClientRequest;
use tungstenite::{Message, stream::MaybeTlsStream};

use crate::common::*;

struct Running {
    _dir: TempDir,
    server: Arc<Server>,
    addr: SocketAddr,
    agent: ureq::Agent,
    _runtime: tokio::runtime::Runtime,
}

fn running() -> Running {
    let dir = tempfile::tempdir().unwrap();
    let data = dir.path().join("data");
    Server::init(&data).unwrap();
    let server = Server::open(&data).unwrap();
    server.create_project("demo", None).unwrap();
    let server = Arc::new(server);
    let runtime = tokio::runtime::Runtime::new().unwrap();
    let listener = runtime
        .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
        .unwrap();
    let addr = listener.local_addr().unwrap();
    runtime.spawn(minifactory_server::http::serve_plain(
        listener,
        Arc::clone(&server),
        std::future::pending(),
    ));
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    Running {
        _dir: dir,
        server,
        addr,
        agent,
        _runtime: runtime,
    }
}

impl Running {
    fn token(&self, kind: TokenKind) -> (String, String) {
        let minted = self
            .server
            .mint(kind, "test", &["demo".to_owned()], None)
            .unwrap();
        (minted.id, minted.token)
    }

    /// POSTs `message` to the endpoint: the status and the JSON answer, if any.
    fn post(&self, token: Option<&str>, message: &Value) -> (u16, Value) {
        let mut request = self.agent.post(&format!("http://{}/p/demo/mcp", self.addr));
        if let Some(token) = token {
            request = request.header("Authorization", &format!("Bearer {token}"));
        }
        let mut response = request.send(message.to_string()).unwrap();
        let status = response.status().as_u16();
        let body = response.body_mut().read_to_vec().unwrap();
        let json = serde_json::from_slice(&body).unwrap_or(Value::Null);
        (status, json)
    }

    fn rpc(&self, token: &str, method: &str, params: Value) -> Value {
        let (status, answer) = self.post(
            Some(token),
            &json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }),
        );
        assert_eq!(status, 200, "{answer}");
        answer
    }

    /// A tool call: whether it was refused, and the JSON it answered.
    fn call(&self, token: &str, tool: &str, arguments: Value) -> (bool, Value) {
        let answer = self.rpc(
            token,
            "tools/call",
            json!({ "name": tool, "arguments": arguments }),
        );
        let result = &answer["result"];
        let text = result["content"][0]["text"].as_str().unwrap();
        (
            result["isError"].as_bool().unwrap(),
            serde_json::from_str(text).unwrap(),
        )
    }
}

fn create_decision() -> Value {
    serde_json::to_value(Create {
        actor: HUMAN,
        numbering: Numbering::Next,
        definition: Definition::Decision(decision(1)),
    })
    .unwrap()
}

fn accept_decision() -> Value {
    serde_json::to_value(Append {
        actor: HUMAN,
        id: EntityId::Decision(DecisionId::new(1)),
        sequence: 1,
        event: Event::Decision(DecisionEvent::Accepted {
            decision: DecisionId::new(1),
        }),
    })
    .unwrap()
}

#[test]
fn a_client_initializes_and_lists_one_tool_per_command_and_query() {
    let running = running();
    let (_, token) = running.token(TokenKind::Human);
    let init = running.rpc(
        &token,
        "initialize",
        json!({ "protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"} }),
    );
    assert_eq!(init["result"]["protocolVersion"], "2025-03-26");
    assert!(init["result"]["capabilities"]["tools"].is_object());

    let (status, notified) = running.post(
        Some(&token),
        &json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
    );
    assert_eq!((status, notified), (202, Value::Null));

    let listed = running.rpc(&token, "tools/list", json!({}));
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    let expected: Vec<&str> = TOOLS.iter().map(|tool| tool.name).collect();
    assert_eq!(names, expected);
    for name in [
        "create", "append", "group", "allocate", "entity", "entities", "history", "sync_id",
    ] {
        assert!(names.contains(&name), "no tool {name}");
    }
}

#[test]
fn a_human_token_accepts_a_decision_and_a_runner_token_is_refused() {
    let running = running();
    let (_, human) = running.token(TokenKind::Human);
    let (_, runner) = running.token(TokenKind::Runner);

    let (refused, _) = running.call(&runner, "create", create_decision());
    assert!(
        refused,
        "a runner token wrote a record whose actor is the human"
    );
    let (refused, created) = running.call(&human, "create", create_decision());
    assert!(!refused, "{created}");

    let (refused, body) = running.call(&runner, "append", accept_decision());
    assert!(refused);
    assert!(matches!(
        serde_json::from_value::<Refusal>(body).unwrap(),
        Refusal::Forbidden { .. }
    ));

    let (refused, body) = running.call(&human, "append", accept_decision());
    assert!(!refused, "{body}");
    let written: Written = serde_json::from_value(body).unwrap();
    assert_eq!(written.sync_id, 2);

    // The record was written as the human, by the human's token.
    let (_, history) = running.call(&human, "history", json!({ "id": "DEC-0001" }));
    assert_eq!(history[1]["actor"], serde_json::to_value(HUMAN).unwrap());
}

#[test]
fn no_token_an_unknown_one_and_a_revoked_one_are_refused_with_401() {
    let running = running();
    let (id, token) = running.token(TokenKind::Human);
    let ping = json!({ "jsonrpc": "2.0", "id": 1, "method": "ping" });
    assert_eq!(running.post(None, &ping).0, 401);
    assert_eq!(running.post(Some("mf_unknown"), &ping).0, 401);
    assert_eq!(running.post(Some(&token), &ping).0, 200);
    running.server.revoke(&id).unwrap();
    assert_eq!(running.post(Some(&token), &ping).0, 401);
}

#[test]
fn a_bad_call_is_an_answer_not_a_dropped_request() {
    let running = running();
    let (_, token) = running.token(TokenKind::Human);
    let unknown = running.rpc(&token, "tools/call", json!({ "name": "nope" }));
    assert_eq!(unknown["error"]["code"], -32602);
    let (refused, body) = running.call(&token, "entity", json!({}));
    assert!(refused);
    assert!(matches!(
        serde_json::from_value::<Refusal>(body).unwrap(),
        Refusal::BadRequest { .. }
    ));
    let missing = running.rpc(&token, "resources/list", json!({}));
    assert_eq!(missing["error"]["code"], -32601);
}

#[test]
fn a_write_through_mcp_takes_the_next_sync_id_and_reaches_websocket_subscribers() {
    let running = running();
    let (_, token) = running.token(TokenKind::Human);
    let mut request = format!("ws://{}/p/demo/sync", running.addr)
        .into_client_request()
        .unwrap();
    request
        .headers_mut()
        .insert("authorization", format!("Bearer {token}").parse().unwrap());
    let (mut socket, _) = tungstenite::connect(request).unwrap();
    match socket.get_mut() {
        MaybeTlsStream::Plain(stream) => stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap(),
        _ => unreachable!("the tests speak plain HTTP"),
    }
    let bootstrap = ClientMessage::Bootstrap {
        sync_id: None,
        groups: vec![SyncGroup::Project],
    };
    socket
        .send(Message::text(serde_json::to_string(&bootstrap).unwrap()))
        .unwrap();
    let next = |socket: &mut tungstenite::WebSocket<MaybeTlsStream<std::net::TcpStream>>| loop {
        match socket.read().unwrap() {
            Message::Text(text) => {
                return serde_json::from_str::<ServerMessage>(text.as_str()).unwrap();
            }
            Message::Ping(_) | Message::Pong(_) => {}
            other => panic!("unexpected frame {other:?}"),
        }
    };
    assert!(matches!(next(&mut socket), ServerMessage::Snapshot { .. }));

    let (refused, body) = running.call(&token, "create", create_decision());
    assert!(!refused, "{body}");
    let written: Written = serde_json::from_value(body).unwrap();
    assert_eq!(written.sync_id, 1);
    match next(&mut socket) {
        ServerMessage::Delta(delta) => {
            assert_eq!(delta.sync_id, 1);
            assert_eq!(delta.entities.len(), 1);
        }
        other => panic!("expected a delta, got {other:?}"),
    }
    let (_, sync_id) = running.call(&token, "sync_id", json!({}));
    assert_eq!(sync_id["sync_id"], 1);
}

#[test]
fn the_endpoint_opens_no_stream() {
    let running = running();
    let (_, token) = running.token(TokenKind::Human);
    let status = running
        .agent
        .get(&format!("http://{}/p/demo/mcp", running.addr))
        .header("Authorization", &format!("Bearer {token}"))
        .call()
        .unwrap()
        .status()
        .as_u16();
    assert_eq!(status, 405);
}

// MIS-0251: the policy is the server's sweep, never a request.
#[test]
fn no_token_kind_writes_as_the_policy_or_assumes_by_hand_over_mcp() {
    let running = running();
    let (_, human) = running.token(TokenKind::Human);
    let (_, owner) = running.token(TokenKind::Owner);
    let (_, runner) = running.token(TokenKind::Runner);
    let question = serde_json::to_value(Create {
        actor: minifactory_model::Role::Coder,
        numbering: Numbering::Next,
        definition: Definition::Question(question(1)),
    })
    .unwrap();
    let (refused, body) = running.call(&human, "create", question);
    assert!(!refused, "{body}");
    for token in [&human, &owner, &runner] {
        for actor in [minifactory_model::Role::Policy, HUMAN] {
            let assume = serde_json::to_value(Append {
                actor,
                id: EntityId::Question(minifactory_model::QuestionId::new(1)),
                sequence: 1,
                event: Event::Question(minifactory_model::QuestionEvent::Assumed { at: t(9) }),
            })
            .unwrap();
            let (refused, _) = running.call(token, "append", assume);
            assert!(refused, "{actor} assumed over MCP");
        }
    }
}
