//! The HTTP API (DEC-0105): one JSON route per command and query under `/p/<slug>/`, the
//! owner's commands under `/server/`, drive files and logs up and down, and `/health`.
//! Every route but `/health` needs a bearer token.

use std::collections::HashMap;
use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::body::Bytes;
use axum::extract::ws::WebSocketUpgrade;
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use minifactory_model::{DriveId, EntityId, MissionId, Role, SessionId};
use minifactory_protocol::{
    Bundle, Claim, Claimed, Command, CreateProject, EventsBatch, EventsQuery, EventsTable, Finish,
    Kind, MintToken, PROTOCOL_VERSION, ProjectCreated, Refusal, RevokeToken, Revoked, SyncId,
    Usage, VERSION_HEADER,
};
use serde::de::DeserializeOwned;

use crate::checks_flow;
use crate::config::{Config, ConfigError};
use crate::project::Project;
use crate::server::Server;
use crate::writer::{Caller, Done, Import, Work};

/// The largest body a route reads: a notebook save of 50 MB with its framing.
const BODY_LIMIT: usize = 64 * 1024 * 1024;

/// A refusal as an HTTP answer: its status, and the refusal as JSON.
struct Refused(Refusal);

impl From<Refusal> for Refused {
    fn from(refusal: Refusal) -> Self {
        Self(refusal)
    }
}

const fn status(refusal: &Refusal) -> StatusCode {
    match refusal {
        Refusal::Model { .. } => StatusCode::UNPROCESSABLE_ENTITY,
        Refusal::Moved { .. } => StatusCode::CONFLICT,
        Refusal::Unauthorized { .. } => StatusCode::UNAUTHORIZED,
        Refusal::Forbidden { .. } => StatusCode::FORBIDDEN,
        Refusal::NotFound { .. } => StatusCode::NOT_FOUND,
        Refusal::BadRequest { .. } | Refusal::Version { .. } => StatusCode::BAD_REQUEST,
        Refusal::Internal { .. } => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        (status(&self.0), Json(self.0)).into_response()
    }
}

type Answer = Result<Response, Refused>;

/// The router of a server.
pub fn router(server: Arc<Server>) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/server/create_project", post(create_project))
        .route("/server/mint_token", post(mint_token))
        .route("/server/revoke_token", post(revoke_token))
        .route("/p/{slug}/create", post(create))
        .route("/p/{slug}/append", post(append))
        .route("/p/{slug}/group", post(group))
        .route("/p/{slug}/allocate", post(allocate))
        .route("/p/{slug}/create_with_drive", post(create_with_drive))
        .route("/p/{slug}/activate", post(activate))
        .route("/p/{slug}/change_settings", post(change_settings))
        .route("/p/{slug}/clean_drive", post(clean_drive))
        .route("/p/{slug}/end_session", post(end_session))
        .route("/p/{slug}/claim", post(claim))
        .route("/p/{slug}/jobs", get(jobs))
        .route("/p/{slug}/release", post(release))
        .route("/p/{slug}/jobs/{job}/heartbeat", post(heartbeat))
        .route("/p/{slug}/jobs/{job}/finish", post(finish))
        .route("/p/{slug}/jobs/{job}/return", post(give_back))
        .route("/p/{slug}/machines", get(machines))
        .route("/p/{slug}/inbox", get(inbox))
        .route("/p/{slug}/entity/{id}", get(entity))
        .route("/p/{slug}/entities/{kind}", get(entities))
        .route("/p/{slug}/history/{id}", get(history))
        .route("/p/{slug}/events", post(events))
        .route("/p/{slug}/events/query", post(events_query))
        .route("/p/{slug}/github", post(github_webhook))
        .route("/p/{slug}/runs/{mission}/{run}/log", get(run_log))
        .route("/p/{slug}/runs/{mission}/{run}/workflow", get(run_workflow))
        .route("/p/{slug}/rerun", post(rerun))
        .route("/p/{slug}/workspace/{mission}/{role}", get(workspace))
        .route("/p/{slug}/sync_id", get(sync_id))
        .route("/p/{slug}/settings", get(settings))
        .route("/p/{slug}/export/state", get(export_state))
        .route("/p/{slug}/export/events", get(export_events))
        .route("/p/{slug}/export/saves", get(export_saves))
        .route("/p/{slug}/export/settings", get(export_settings))
        .route("/p/{slug}/export/files", get(export_files))
        .route("/p/{slug}/export/files/{drive}", get(export_file_bundle))
        .route("/p/{slug}/import/begin", post(import_begin))
        .route("/p/{slug}/import/events", post(import_events))
        .route("/p/{slug}/import/settings", post(import_settings))
        .route("/p/{slug}/import/save", post(import_save))
        .route("/p/{slug}/import/files/{drive}", post(import_files))
        .route("/p/{slug}/import/log/{session}", post(import_log))
        .route("/p/{slug}/import/finish", post(import_finish))
        .route("/p/{slug}/sync", get(sync))
        .route(
            "/p/{slug}/mcp",
            post(mcp).get(mcp_no_stream).delete(mcp_no_stream),
        )
        .route("/p/{slug}/drives/{drive}/saves", post(save).get(saves))
        .route("/p/{slug}/drives/{drive}/saves/{save}", get(save_files))
        .route(
            "/p/{slug}/drives/{drive}/files/save",
            post(save_drive_files),
        )
        .route(
            "/p/{slug}/drives/{drive}/files/restore",
            post(restore_drive_files),
        )
        .route("/p/{slug}/logs/{session}", post(append_log).get(log))
        .layer(DefaultBodyLimit::max(BODY_LIMIT))
        .with_state(server)
}

/// The sync WebSocket: the same tokens as every route, then `sync::run` on the upgraded
/// connection. Buffers are small and unshared (DEC-0108): axum's defaults hold 128 KB per
/// idle connection.
async fn sync(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    upgrade: WebSocketUpgrade,
) -> Answer {
    let (project, caller) = reach(&server, &headers, slug).await?;
    let limits = server.sync_limits();
    Ok(upgrade
        .read_buffer_size(limits.read_buffer)
        .write_buffer_size(0)
        .max_write_buffer_size(limits.max_message)
        .max_message_size(limits.max_message)
        .max_frame_size(limits.max_message)
        .on_upgrade(move |socket| crate::sync::run(socket, project, caller, limits)))
}

/// MCP: the same tokens, then one JSON-RPC message in and one out. A notification is
/// acknowledged with 202 and no body, as the streamable HTTP transport asks.
async fn mcp(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    let (project, caller) = reach(&server, &headers, slug).await?;
    Ok(match crate::mcp::handle(&project, caller, &bytes).await {
        Some(message) => Json(message).into_response(),
        None => StatusCode::ACCEPTED.into_response(),
    })
}

/// The endpoint opens no server-initiated stream and keeps no session to end.
async fn mcp_no_stream() -> StatusCode {
    StatusCode::METHOD_NOT_ALLOWED
}

/// Runs a call on the server's own database off the async workers.
async fn blocking<T: Send + 'static>(
    call: impl FnOnce() -> Result<T, Refusal> + Send + 'static,
) -> Result<T, Refusal> {
    tokio::task::spawn_blocking(call)
        .await
        .map_err(|err| Refusal::internal(err.to_string()))?
}

fn authorization(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

/// A client that names a protocol version must name this server's (DEC-0105).
fn check_version(headers: &HeaderMap) -> Result<(), Refusal> {
    let Some(value) = headers.get(VERSION_HEADER) else {
        return Ok(());
    };
    let text = value.to_str().unwrap_or_default().trim().to_owned();
    if text.parse::<u32>() == Ok(PROTOCOL_VERSION) {
        Ok(())
    } else {
        Err(Refusal::Version {
            client: text,
            server: PROTOCOL_VERSION,
        })
    }
}

/// The project a request names and who sent it.
async fn reach(
    server: &Arc<Server>,
    headers: &HeaderMap,
    slug: String,
) -> Result<(Arc<Project>, Caller), Refusal> {
    check_version(headers)?;
    let authorization = authorization(headers);
    let server = Arc::clone(server);
    blocking(move || {
        let token = server.authorize(authorization.as_deref(), &slug)?;
        Ok((server.project(&slug)?, token.caller()))
    })
    .await
}

async fn owner(server: &Arc<Server>, headers: &HeaderMap) -> Result<String, Refusal> {
    check_version(headers)?;
    let authorization = authorization(headers);
    let server = Arc::clone(server);
    blocking(move || Ok(server.authorize_owner(authorization.as_deref())?.id)).await
}

fn body<T: DeserializeOwned>(bytes: &Bytes) -> Result<T, Refusal> {
    serde_json::from_slice(bytes).map_err(|err| Refusal::bad_request(format!("the body: {err}")))
}

fn parsed<T: std::str::FromStr<Err: std::fmt::Display>>(
    what: &str,
    text: &str,
) -> Result<T, Refusal> {
    text.parse()
        .map_err(|err| Refusal::bad_request(format!("{text:?} is no {what}: {err}")))
}

/// The `actor` of a request's query string: the role a save or a log is written as.
fn actor(query: &HashMap<String, String>) -> Result<Role, Refusal> {
    let text = query
        .get("actor")
        .ok_or_else(|| Refusal::bad_request("name the actor: ?actor=<role>"))?;
    parsed("role", text)
}

fn done(done: Done) -> Response {
    match done {
        Done::Written(written) | Done::Replayed(written) => Json(written).into_response(),
        Done::Allocated(allocated) => Json(allocated).into_response(),
        Done::Saved(saved) => Json(saved).into_response(),
        Done::Files(files) => Json(files.answer).into_response(),
        Done::Logged { bytes } => Json(serde_json::json!({ "bytes": bytes })).into_response(),
        Done::Imported { accepted } => {
            Json(serde_json::json!({ "accepted": accepted })).into_response()
        }
        Done::Leased { lease, .. } => Json(lease).into_response(),
        // A claim is answered by its own route, which adds the job's token.
        Done::Claimed { taken, .. } => Json(taken.map(|taken| taken.job)).into_response(),
        Done::Expired(_) => Json(serde_json::json!({})).into_response(),
        Done::Released(released) => Json(released).into_response(),
    }
}

/// A command, its body read only once the token is known to reach the project.
async fn command<T: DeserializeOwned>(
    server: Arc<Server>,
    headers: HeaderMap,
    slug: String,
    bytes: Bytes,
    wrap: fn(T) -> Command,
) -> Answer {
    let (project, caller) = reach(&server, &headers, slug).await?;
    let command = wrap(body(&bytes)?);
    Ok(done(project.write(caller, Work::Command(command)).await?))
}

async fn create(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    command(server, headers, slug, bytes, Command::Create).await
}

async fn append(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    command(server, headers, slug, bytes, Command::Append).await
}

async fn group(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    command(server, headers, slug, bytes, Command::Group).await
}

async fn allocate(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    command(server, headers, slug, bytes, Command::Allocate).await
}

async fn create_with_drive(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    command(server, headers, slug, bytes, Command::CreateWithDrive).await
}

async fn activate(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    command(server, headers, slug, bytes, Command::Activate).await
}

async fn change_settings(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    command(server, headers, slug, bytes, Command::ChangeSettings).await
}

async fn settings(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Answer {
    let (project, _) = reach(&server, &headers, slug).await?;
    Ok(Json(project.settings().await?).into_response())
}

async fn clean_drive(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    command(server, headers, slug, bytes, Command::CleanDrive).await
}

/// The end of a session: a bundle of two files, `command` (the JSON of
/// [`minifactory_protocol::EndSession`]) and `log`, the session's log, empty for none.
async fn end_session(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    let (project, caller) = reach(&server, &headers, slug).await?;
    let bundle = Bundle::decode(&bytes).map_err(|err| Refusal::bad_request(err.to_string()))?;
    let mut command = None;
    let mut log = Vec::new();
    let mut seen = Vec::new();
    for file in bundle.files {
        if seen.contains(&file.path) {
            return Err(Refusal::bad_request(format!("{:?} is given twice", file.path)).into());
        }
        seen.push(file.path.clone());
        match file.path.as_str() {
            "command" => {
                command = Some(
                    serde_json::from_slice(&file.bytes)
                        .map_err(|err| Refusal::bad_request(format!("the command: {err}")))?,
                );
            }
            "log" => log = file.bytes,
            other => {
                return Err(
                    Refusal::bad_request(format!("{other:?} is no part of this write")).into(),
                );
            }
        }
    }
    let command = command.ok_or_else(|| Refusal::bad_request("the bundle holds no command"))?;
    Ok(done(
        project
            .write(caller, Work::EndSession { command, log })
            .await?,
    ))
}

/// A batch of scrubbed events for the project's warehouse.
async fn events(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    let (project, _) = reach(&server, &headers, slug).await?;
    let batch: EventsBatch = body(&bytes)?;
    let ack = blocking(move || {
        let now = now_ms();
        let ack = project
            .warehouse()
            .append_batch(&batch.events, now)
            .map_err(|err| Refusal::internal(err.to_string()))?;
        if ack.accepted > 0 {
            project.warehouse().evaluate_later(now);
        }
        Ok(ack)
    })
    .await?;
    Ok(Json(ack).into_response())
}

/// A query over the project's warehouse, read-only and within the time limit. A query the
/// warehouse cannot answer, a write or a slow one, is the client's to fix: 400.
async fn events_query(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    let (project, _) = reach(&server, &headers, slug).await?;
    let query: EventsQuery = body(&bytes)?;
    let table = blocking(move || {
        project
            .warehouse()
            .query(&query.sql)
            .map_err(|err| Refusal::bad_request(one_line(&err.to_string())))
    })
    .await?;
    Ok(Json(EventsTable {
        columns: table.columns,
        rows: table.rows,
    })
    .into_response())
}

/// The first line of `text`: a refusal says why in one line, whatever DuckDB printed.
fn one_line(text: &str) -> String {
    text.lines().next().unwrap_or_default().to_owned()
}

fn now_seconds() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs())
}

/// A runner claims a job: the job and the token that writes for it, or `null` when no
/// job fits its offer.
async fn claim(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    let (project, caller) = reach(&server, &headers, slug.clone()).await?;
    let claim: Claim = body(&bytes)?;
    let work = Work::Claim {
        claim,
        at: now_seconds(),
    };
    let Done::Claimed {
        taken: Some(taken), ..
    } = project.write(caller, work).await?
    else {
        return Ok(Json(serde_json::Value::Null).into_response());
    };
    let job = taken.job;
    let minting = Arc::clone(&server);
    let minted = {
        let job = job.clone();
        blocking(move || minting.mint_job(&slug, &job)).await?
    };
    Ok(Json(Claimed {
        job,
        token: minted.token,
    })
    .into_response())
}

async fn heartbeat(
    State(server): State<Arc<Server>>,
    Path((slug, job)): Path<(String, String)>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    let job: u64 = parsed("job number", &job)?;
    let (project, caller) = reach(&server, &headers, slug).await?;
    let usage: Usage = if bytes.is_empty() {
        Usage::default()
    } else {
        body(&bytes)?
    };
    let work = Work::Heartbeat {
        job,
        usage,
        at: now_seconds(),
    };
    Ok(done(project.write(caller, work).await?))
}

/// A runner that stops gives the lease of a job back.
async fn give_back(
    State(server): State<Arc<Server>>,
    Path((slug, job)): Path<(String, String)>,
    headers: HeaderMap,
) -> Answer {
    let job: u64 = parsed("job number", &job)?;
    let (project, caller) = reach(&server, &headers, slug).await?;
    let work = Work::GiveBack {
        job,
        at: now_seconds(),
    };
    Ok(done(project.write(caller, work).await?))
}

/// The pools runners have offered, with the slots busy in each.
async fn machines(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Answer {
    let (project, _) = reach(&server, &headers, slug).await?;
    Ok(Json(project.machines().await?).into_response())
}

/// The end of a job: a bundle of `command` (the JSON of [`Finish`]) and `log`.
async fn finish(
    State(server): State<Arc<Server>>,
    Path((slug, job)): Path<(String, String)>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    let job: u64 = parsed("job number", &job)?;
    let (project, caller) = reach(&server, &headers, slug).await?;
    let bundle = Bundle::decode(&bytes).map_err(|err| Refusal::bad_request(err.to_string()))?;
    let mut finish: Option<Finish> = None;
    let mut log = Vec::new();
    for file in bundle.files {
        match file.path.as_str() {
            "command" => finish = Some(body(&Bytes::from(file.bytes))?),
            "log" => log = file.bytes,
            other => {
                return Err(
                    Refusal::bad_request(format!("{other:?} is no part of this write")).into(),
                );
            }
        }
    }
    let finish = finish.ok_or_else(|| Refusal::bad_request("the bundle holds no command"))?;
    let work = Work::Finish {
        job,
        finish,
        log,
        at: now_seconds(),
    };
    Ok(done(project.write(caller, work).await?))
}

/// The human asks for a run: the held jobs of the named missions are released and the
/// answer says where each waits. Nothing is started here.
async fn release(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    let (project, caller) = reach(&server, &headers, slug).await?;
    let release: minifactory_protocol::Release = body(&bytes)?;
    Ok(done(project.write(caller, Work::Release(release)).await?))
}

async fn jobs(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Answer {
    let (project, _) = reach(&server, &headers, slug).await?;
    Ok(Json(project.jobs().await?).into_response())
}

async fn inbox(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Answer {
    let (project, _) = reach(&server, &headers, slug).await?;
    Ok(Json(project.inbox().await?).into_response())
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_millis()).ok())
        .unwrap_or(0)
}

async fn entity(
    State(server): State<Arc<Server>>,
    Path((slug, id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Answer {
    let id: EntityId = parsed("identifier", &id)?;
    let (project, _) = reach(&server, &headers, slug).await?;
    let found = project
        .entity(id)
        .await?
        .ok_or_else(|| Refusal::not_found(format!("{id} does not exist")))?;
    Ok(Json(found).into_response())
}

async fn entities(
    State(server): State<Arc<Server>>,
    Path((slug, kind)): Path<(String, String)>,
    headers: HeaderMap,
) -> Answer {
    let kind: Kind = serde_json::from_value(serde_json::Value::String(kind.clone()))
        .map_err(|_| Refusal::bad_request(format!("{kind:?} is no kind of entity")))?;
    let (project, _) = reach(&server, &headers, slug).await?;
    Ok(Json(project.entities(kind).await?).into_response())
}

async fn history(
    State(server): State<Arc<Server>>,
    Path((slug, id)): Path<(String, String)>,
    headers: HeaderMap,
) -> Answer {
    let id: EntityId = parsed("identifier", &id)?;
    let (project, _) = reach(&server, &headers, slug).await?;
    Ok(Json(project.history(id).await?).into_response())
}

/// The code host's webhook (DEC-0104): no bearer token, the delivery is signed instead.
/// Nothing is read or changed before the signature holds.
async fn github_webhook(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Result<StatusCode, Refused> {
    let (Some(secret), Some(backend)) = (server.checks().secret.clone(), server.code().cloned())
    else {
        return Err(Refusal::not_found("no webhook is set up on this server").into());
    };
    let text = |name: &str| headers.get(name).and_then(|value| value.to_str().ok());
    if !checks_flow::signed(
        &secret,
        &bytes,
        text("x-hub-signature-256").unwrap_or_default(),
    ) {
        return Err(Refusal::unauthorized("the webhook's signature does not hold").into());
    }
    let Some(notice) = checks_flow::notice(text("x-github-event").unwrap_or_default(), &bytes)
    else {
        return Ok(StatusCode::NO_CONTENT);
    };
    let (project, repository) = {
        let server = Arc::clone(&server);
        let slug = slug.clone();
        blocking(move || Ok((server.project(&slug)?, server.repository(&slug)?))).await?
    };
    let Some(repository) = repository else {
        return Ok(StatusCode::NO_CONTENT);
    };
    checks_flow::refresh_waiting(&project, &backend, &repository, Some(&notice))
        .await
        .map_err(|err| Refusal::internal(err.to_string()))?;
    Ok(StatusCode::ACCEPTED)
}

/// The project's code host and repository, for a request that reads or writes a run.
async fn host(
    server: &Arc<Server>,
    slug: &str,
) -> Result<(Arc<dyn crate::code::CodeBackend>, String), Refusal> {
    let (backend, repository) = {
        let server = Arc::clone(server);
        let slug = slug.to_owned();
        blocking(move || Ok((server.code().cloned(), server.repository(&slug)?))).await?
    };
    match (backend, repository) {
        (Some(backend), Some(repository)) => Ok((backend, repository)),
        (None, _) | (_, None) => Err(Refusal::not_found(
            "this project has no code host to read runs from",
        )),
    }
}

fn flow_refusal(err: crate::change_flow::FlowError) -> Refusal {
    match err {
        crate::change_flow::FlowError::Refused(refusal) => refusal,
        crate::change_flow::FlowError::Code(_) | crate::change_flow::FlowError::Join(_) => {
            Refusal::internal(err.to_string())
        }
    }
}

/// A window of a job's log: `?job=<name>&start=<line>&limit=<lines>`, the end of the log
/// without `start`.
async fn run_log(
    State(server): State<Arc<Server>>,
    Path((slug, mission, run)): Path<(String, String, u64)>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Answer {
    let (project, _) = reach(&server, &headers, slug.clone()).await?;
    let mission: MissionId = parsed("mission", &mission)?;
    let job = query
        .get("job")
        .ok_or_else(|| Refusal::bad_request("name the job: ?job=<name>"))?;
    let number = |name: &str, default: usize| -> Result<usize, Refusal> {
        query
            .get(name)
            .map_or(Ok(default), |text| parsed(name, text))
    };
    let limit = number("limit", 200)?;
    let start = query
        .get("start")
        .map(|text| parsed("start", text))
        .transpose()?;
    let (backend, repository) = host(&server, &slug).await?;
    let window = crate::runs_flow::log(
        &project,
        &backend,
        &repository,
        crate::runs_flow::Window {
            mission,
            run,
            job,
            start,
            limit,
        },
    )
    .await
    .map_err(flow_refusal)?;
    Ok(Json(window).into_response())
}

async fn run_workflow(
    State(server): State<Arc<Server>>,
    Path((slug, mission, run)): Path<(String, String, u64)>,
    headers: HeaderMap,
) -> Answer {
    let (project, _) = reach(&server, &headers, slug.clone()).await?;
    let mission: MissionId = parsed("mission", &mission)?;
    let (backend, repository) = host(&server, &slug).await?;
    let file = crate::runs_flow::workflow(&project, &backend, &repository, mission, run)
        .await
        .map_err(flow_refusal)?;
    Ok(Json(file).into_response())
}

/// Runs the failed jobs of a run again. The human's alone: a job's token cannot ask it.
async fn rerun(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    let (project, caller) = reach(&server, &headers, slug.clone()).await?;
    let asked: minifactory_protocol::Rerun = body(&bytes)?;
    if !caller.kind.may_act_as_human() || !matches!(asked.actor, Role::Human(_)) {
        return Err(Refusal::forbidden("only the human reruns the checks of a change").into());
    }
    let (backend, repository) = host(&server, &slug).await?;
    crate::runs_flow::rerun(&project, &backend, &repository, asked.mission, asked.run)
        .await
        .map_err(flow_refusal)?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

/// The pack of files a session of a role reads for a mission (DEC-0115).
async fn workspace(
    State(server): State<Arc<Server>>,
    Path((slug, mission, role)): Path<(String, String, String)>,
    headers: HeaderMap,
) -> Answer {
    let mission: MissionId = parsed("mission", &mission)?;
    let role: Role = parsed("role", &role)?;
    let (project, caller) = reach(&server, &headers, slug).await?;
    // A job's token reads the pack of its own mission only, and no token but a human's
    // reads as the human.
    if caller.scope.is_some_and(|scope| scope.mission != mission) {
        return Err(Refusal::forbidden("a job reads the workspace of its own mission only").into());
    }
    if role.is_human() && !caller.kind.may_act_as_human() {
        return Err(Refusal::forbidden("only the human reads the workspace as the human").into());
    }
    Ok(Json(project.workspace(mission, role).await?).into_response())
}

async fn sync_id(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Answer {
    let (project, _) = reach(&server, &headers, slug).await?;
    let sync_id = project.sync_id().await?;
    Ok(Json(SyncId { sync_id }).into_response())
}

/// The most events a page of an export holds, whatever the client asks.
const EXPORT_PAGE: u32 = 1000;

async fn export_state(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
) -> Answer {
    let (project, _) = reach(&server, &headers, slug).await?;
    Ok(Json(project.export_state().await?).into_response())
}

async fn export_events(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Answer {
    let number = |name: &str| -> Result<u64, Refusal> {
        query
            .get(name)
            .ok_or_else(|| Refusal::bad_request(format!("name {name}")))
            .and_then(|text| parsed("number", text))
    };
    let after = number("after")?;
    let until = number("until")?;
    let (project, _) = reach(&server, &headers, slug).await?;
    Ok(Json(project.export_events(after, until, EXPORT_PAGE).await?).into_response())
}

async fn export_saves(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Answer {
    let until = parsed(
        "number",
        query
            .get("until")
            .ok_or_else(|| Refusal::bad_request("name until"))?,
    )?;
    let (project, _) = reach(&server, &headers, slug).await?;
    Ok(Json(project.export_saves(until).await?).into_response())
}

async fn export_files(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Answer {
    let until = parsed(
        "number",
        query
            .get("until")
            .ok_or_else(|| Refusal::bad_request("name until"))?,
    )?;
    let (project, _) = reach(&server, &headers, slug).await?;
    Ok(Json(project.export_files(until).await?).into_response())
}

/// The content of one drive's live files as of `until`, as a bundle under their paths.
async fn export_file_bundle(
    State(server): State<Arc<Server>>,
    Path((slug, drive)): Path<(String, String)>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Answer {
    let drive: DriveId = parsed("drive", &drive)?;
    let until = parsed(
        "number",
        query
            .get("until")
            .ok_or_else(|| Refusal::bad_request("name until"))?,
    )?;
    let (project, _) = reach(&server, &headers, slug).await?;
    let bytes = project
        .export_file_bundle(drive, until)
        .await?
        .encode()
        .map_err(|err| Refusal::internal(err.to_string()))?;
    Ok(([(header::CONTENT_TYPE, "application/octet-stream")], bytes).into_response())
}

async fn export_settings(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Answer {
    let until = parsed(
        "number",
        query
            .get("until")
            .ok_or_else(|| Refusal::bad_request("name until"))?,
    )?;
    let (project, _) = reach(&server, &headers, slug).await?;
    Ok(Json(project.export_settings(until).await?).into_response())
}

async fn import_settings(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    import_step(server, headers, slug, || {
        Ok(Import::Settings(body(&bytes)?))
    })
    .await
}

async fn import_step(
    server: Arc<Server>,
    headers: HeaderMap,
    slug: String,
    step: impl FnOnce() -> Result<Import, Refusal>,
) -> Answer {
    let (project, caller) = reach(&server, &headers, slug).await?;
    Ok(done(project.write(caller, Work::Import(step()?)).await?))
}

async fn import_begin(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    import_step(server, headers, slug, || Ok(Import::Begin(body(&bytes)?))).await
}

async fn import_events(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    import_step(server, headers, slug, || Ok(Import::Events(body(&bytes)?))).await
}

/// One save: a bundle holding `meta`, the save's row as JSON, and `files/<path>` for each
/// of its files.
async fn import_save(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    import_step(server, headers, slug, || {
        let sent = Bundle::decode(&bytes).map_err(|err| Refusal::bad_request(err.to_string()))?;
        let mut meta = None;
        let mut files = Vec::new();
        for file in sent.files {
            if file.path == "meta" {
                meta = Some(body(&Bytes::from(file.bytes))?);
            } else if let Some(path) = file.path.strip_prefix("files/") {
                files.push(minifactory_protocol::BundleFile {
                    path: path.to_owned(),
                    bytes: file.bytes,
                });
            } else {
                return Err(Refusal::bad_request(format!(
                    "{:?} is no part of a save",
                    file.path
                )));
            }
        }
        let meta = meta.ok_or_else(|| Refusal::bad_request("the bundle holds no meta"))?;
        Ok(Import::Save {
            meta,
            bundle: Bundle { files },
        })
    })
    .await
}

/// The live files of one drive: a bundle holding `meta`, the files' rows as JSON, and
/// `files/<path>` for the content of each.
async fn import_files(
    State(server): State<Arc<Server>>,
    Path((slug, drive)): Path<(String, String)>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    let drive: DriveId = parsed("drive", &drive)?;
    import_step(server, headers, slug, || {
        let sent = Bundle::decode(&bytes).map_err(|err| Refusal::bad_request(err.to_string()))?;
        let mut meta = None;
        let mut content = Vec::new();
        for file in sent.files {
            if file.path == "meta" {
                meta = Some(body(&Bytes::from(file.bytes))?);
            } else if let Some(path) = file.path.strip_prefix("files/") {
                content.push(minifactory_protocol::BundleFile {
                    path: path.to_owned(),
                    bytes: file.bytes,
                });
            } else {
                return Err(Refusal::bad_request(format!(
                    "{:?} is no part of a drive's files",
                    file.path
                )));
            }
        }
        let files = meta.ok_or_else(|| Refusal::bad_request("the bundle holds no meta"))?;
        Ok(Import::Files {
            drive,
            files,
            bundle: Bundle { files: content },
        })
    })
    .await
}

async fn import_log(
    State(server): State<Arc<Server>>,
    Path((slug, session)): Path<(String, String)>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    let session: SessionId = parsed("session", &session)?;
    import_step(server, headers, slug, || {
        Ok(Import::Log {
            session,
            bytes: bytes.to_vec(),
        })
    })
    .await
}

async fn import_finish(
    State(server): State<Arc<Server>>,
    Path(slug): Path<String>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    import_step(server, headers, slug, || Ok(Import::Finish(body(&bytes)?))).await
}

async fn save(
    State(server): State<Arc<Server>>,
    Path((slug, drive)): Path<(String, String)>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    let drive: DriveId = parsed("drive", &drive)?;
    let actor = actor(&query)?;
    let (project, caller) = reach(&server, &headers, slug).await?;
    let bundle = Bundle::decode(&bytes).map_err(|err| Refusal::bad_request(err.to_string()))?;
    let work = Work::Save {
        drive,
        actor,
        bundle,
        message: query.get("message").cloned().unwrap_or_default(),
        expected: match query.get("expected") {
            Some(text) => Some(parsed("save number", text)?),
            None => None,
        },
    };
    Ok(done(project.write(caller, work).await?))
}

/// A save of the files the drive holds now (DEC-0117).
async fn save_drive_files(
    State(server): State<Arc<Server>>,
    Path((slug, drive)): Path<(String, String)>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Answer {
    let drive: DriveId = parsed("drive", &drive)?;
    let actor = actor(&query)?;
    let (project, caller) = reach(&server, &headers, slug).await?;
    let work = Work::SaveFiles {
        drive,
        actor,
        message: query.get("message").cloned().unwrap_or_default(),
    };
    Ok(done(project.write(caller, work).await?))
}

/// A drive brought back to a save as ordinary changes (DEC-0117).
async fn restore_drive_files(
    State(server): State<Arc<Server>>,
    Path((slug, drive)): Path<(String, String)>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Answer {
    let drive: DriveId = parsed("drive", &drive)?;
    let actor = actor(&query)?;
    let named = |name: &str| {
        query
            .get(name)
            .ok_or_else(|| Refusal::bad_request(format!("name {name}")))
    };
    let restore = minifactory_protocol::FilesRestore {
        batch: named("batch")?.clone(),
        drive,
        session: parsed("session", named("session")?)?,
        actor,
        save: parsed("save number", named("save")?)?,
        since: parsed("number", named("since")?)?,
    };
    let (project, caller) = reach(&server, &headers, slug).await?;
    Ok(done(
        project.write(caller, Work::RestoreFiles(restore)).await?,
    ))
}

async fn saves(
    State(server): State<Arc<Server>>,
    Path((slug, drive)): Path<(String, String)>,
    headers: HeaderMap,
) -> Answer {
    let drive: DriveId = parsed("drive", &drive)?;
    let (project, _) = reach(&server, &headers, slug).await?;
    Ok(Json(project.saves(drive).await?).into_response())
}

async fn save_files(
    State(server): State<Arc<Server>>,
    Path((slug, drive, save)): Path<(String, String, String)>,
    headers: HeaderMap,
) -> Answer {
    let drive: DriveId = parsed("drive", &drive)?;
    let save: u64 = parsed("save number", &save)?;
    let (project, _) = reach(&server, &headers, slug).await?;
    let bundle = project
        .save_files(drive, save)
        .await?
        .ok_or_else(|| Refusal::not_found(format!("{drive} has no save {save}")))?;
    let bytes = bundle
        .encode()
        .map_err(|err| Refusal::internal(err.to_string()))?;
    Ok(([(header::CONTENT_TYPE, "application/octet-stream")], bytes).into_response())
}

async fn append_log(
    State(server): State<Arc<Server>>,
    Path((slug, session)): Path<(String, String)>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    let session: SessionId = parsed("session", &session)?;
    let actor = actor(&query)?;
    let (project, caller) = reach(&server, &headers, slug).await?;
    let work = Work::Log {
        session,
        actor,
        bytes: bytes.to_vec(),
    };
    Ok(done(project.write(caller, work).await?))
}

async fn log(
    State(server): State<Arc<Server>>,
    Path((slug, session)): Path<(String, String)>,
    headers: HeaderMap,
) -> Answer {
    let session: SessionId = parsed("session", &session)?;
    let (project, _) = reach(&server, &headers, slug).await?;
    let bytes = project
        .log(session)
        .await?
        .ok_or_else(|| Refusal::not_found(format!("{session} has no log")))?;
    Ok(([(header::CONTENT_TYPE, "text/plain; charset=utf-8")], bytes).into_response())
}

async fn create_project(
    State(server): State<Arc<Server>>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    owner(&server, &headers).await?;
    let request: CreateProject = body(&bytes)?;
    let slug = request.slug.clone();
    blocking(move || server.create_project(&request.slug, request.repository.as_deref())).await?;
    Ok(Json(ProjectCreated { slug }).into_response())
}

async fn mint_token(State(server): State<Arc<Server>>, headers: HeaderMap, bytes: Bytes) -> Answer {
    let by = owner(&server, &headers).await?;
    let request: MintToken = body(&bytes)?;
    let minted =
        blocking(move || server.mint(request.kind, &request.name, &request.projects, Some(&by)))
            .await?;
    Ok(Json(minted).into_response())
}

async fn revoke_token(
    State(server): State<Arc<Server>>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Answer {
    owner(&server, &headers).await?;
    let request: RevokeToken = body(&bytes)?;
    let id = request.id.clone();
    blocking(move || server.revoke(&request.id)).await?;
    Ok(Json(Revoked { id }).into_response())
}

/// Serves plain HTTP on `listener` until `shutdown` resolves. The caller checked the
/// address: [`serve`] does, for the binary.
pub async fn serve_plain(
    listener: tokio::net::TcpListener,
    server: Arc<Server>,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    axum::serve(listener, router(server))
        .with_graceful_shutdown(shutdown)
        .await
}

/// Why `serve` stopped.
#[derive(Debug, thiserror::Error)]
pub enum ServeError {
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error("{what}: {source}")]
    Io {
        what: String,
        #[source]
        source: std::io::Error,
    },
}

/// Makes ring the process's TLS provider. Another part of the process may have installed
/// it first, which is as good.
#[expect(
    deprecated,
    reason = "ring builds without cmake and keeps the licence set of deny.toml; the server's TLS needs no post-quantum key exchange yet"
)]
pub(crate) fn install_ring() {
    rustls::crypto::ring::default_provider()
        .install_default()
        .ok();
}

/// Serves `server` as its configuration says: HTTPS from its certificate, or plain HTTP
/// on a loopback address only.
pub async fn serve(
    server: Arc<Server>,
    config: &Config,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<SocketAddr, ServeError> {
    config.check()?;
    match &config.tls {
        None => {
            let listener =
                tokio::net::TcpListener::bind(config.listen)
                    .await
                    .map_err(|source| ServeError::Io {
                        what: format!("cannot listen on {}", config.listen),
                        source,
                    })?;
            serve_plain(listener, server, shutdown)
                .await
                .map_err(|source| ServeError::Io {
                    what: "serving".to_owned(),
                    source,
                })?;
        }
        Some(tls) => {
            install_ring();
            let rustls = axum_server::tls_rustls::RustlsConfig::from_pem_file(&tls.cert, &tls.key)
                .await
                .map_err(|source| ServeError::Io {
                    what: format!(
                        "cannot read {} and {}",
                        tls.cert.display(),
                        tls.key.display()
                    ),
                    source,
                })?;
            let handle = axum_server::Handle::new();
            let stopping = handle.clone();
            tokio::spawn(async move {
                shutdown.await;
                stopping.graceful_shutdown(None);
            });
            axum_server::bind_rustls(config.listen, rustls)
                .handle(handle)
                .serve(router(server).into_make_service())
                .await
                .map_err(|source| ServeError::Io {
                    what: "serving".to_owned(),
                    source,
                })?;
        }
    }
    Ok(config.listen)
}
