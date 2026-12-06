//! The sync WebSocket of one project (DEC-0105, DEC-0108): a client `bootstrap`s the
//! groups it keeps, `mutate`s, and hears every accepted write of the project as a `delta`.
//!
//! The connection only listens to the writer's announcements: it never holds the writer
//! back. A client too slow to take them is disconnected, and bootstraps again.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{CloseFrame, Message, WebSocket};
use minifactory_model::DriveId;
use minifactory_protocol::{ClientMessage, Delta, Refusal, ServerMessage, SyncGroup, Versioned};
use tokio::sync::broadcast::{
    self,
    error::{RecvError, TryRecvError},
};
use tokio::time::{MissedTickBehavior, interval, timeout};

use crate::project::Project;
use crate::writer::{Announced, Caller, Done, Work};

mod staged;
use staged::Staging;

/// The close code of a client that fell behind: "try again later".
const TRY_AGAIN: u16 = 1013;

/// The timings and sizes of a connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncLimits {
    /// A ping this often; a client silent through three of them is gone.
    pub ping: Duration,
    /// How long one frame may take to be written before the client counts as stalled.
    pub send_timeout: Duration,
    pub read_buffer: usize,
    /// The largest message either way.
    pub max_message: usize,
}

impl Default for SyncLimits {
    fn default() -> Self {
        Self {
            ping: Duration::from_secs(30),
            send_timeout: Duration::from_secs(10),
            read_buffer: 4 * 1024,
            max_message: 1024 * 1024,
        }
    }
}

/// What one connection knows of its client.
#[derive(Default)]
struct Client {
    groups: Vec<SyncGroup>,
    /// The `syncId` its last bootstrap was as of: announcements up to it are in that
    /// answer already. `None` before the first bootstrap.
    floor: Option<u64>,
    /// Mutations sent and not yet confirmed: their `delta` goes whole, whatever the groups.
    pending: HashSet<String>,
    /// The drives it sent a batch to: it hears the changes of the others to them.
    drives: HashSet<DriveId>,
    /// Batches of file changes sent and not yet answered: their announcement is not sent
    /// back to this connection, whose answer holds it.
    files_pending: HashSet<String>,
    /// The chunks of large files sent ahead of the batch that names them.
    staging: Staging,
}

impl Client {
    fn keeps(&self, versioned: &Versioned) -> bool {
        self.groups
            .iter()
            .any(|group| group.holds(&versioned.entity))
    }
}

/// Sends one message; false if the client did not take it in time or has gone.
async fn send(socket: &mut WebSocket, limits: &SyncLimits, message: &ServerMessage) -> bool {
    let Ok(text) = serde_json::to_string(message) else {
        return false;
    };
    matches!(
        timeout(limits.send_timeout, socket.send(Message::Text(text.into()))).await,
        Ok(Ok(()))
    )
}

fn refused(mutation: Option<String>, refusal: Refusal) -> ServerMessage {
    ServerMessage::Refused { mutation, refusal }
}

/// Serves one connection until either side ends it.
pub async fn run(mut socket: WebSocket, project: Arc<Project>, caller: Caller, limits: SyncLimits) {
    // Listening before any bootstrap reads, so no write falls between them.
    let mut announced = project.subscribe();
    let mut client = Client::default();
    let mut ping = interval(limits.ping);
    ping.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut silent = 0_u32;
    loop {
        let alive = tokio::select! {
            incoming = socket.recv() => match incoming {
                None | Some(Err(_)) => false,
                Some(Ok(message)) => {
                    silent = 0;
                    handle(&mut socket, &limits, &project, &caller, &mut client, message).await
                        // What the writer announced meanwhile goes out before the next
                        // message is read, so a bootstrap never overtakes the
                        // confirmation of a mutation sent before it.
                        && drain(&mut socket, &limits, &caller, &mut client, &mut announced).await
                }
            },
            heard = announced.recv() => match heard {
                Ok(announced) => forward(&mut socket, &limits, &caller, &mut client, &announced).await,
                Err(RecvError::Lagged(_)) => {
                    close_slow(&mut socket, &limits).await;
                    false
                }
                Err(RecvError::Closed) => false,
            },
            _ = ping.tick() => {
                silent += 1;
                silent <= 3 && matches!(
                    timeout(limits.send_timeout, socket.send(Message::Ping(Vec::new().into()))).await,
                    Ok(Ok(()))
                )
            }
        };
        if !alive {
            return;
        }
    }
}

async fn close_slow(socket: &mut WebSocket, limits: &SyncLimits) {
    let frame = Message::Close(Some(CloseFrame {
        code: TRY_AGAIN,
        reason: "too slow: bootstrap again".into(),
    }));
    // A client that does not read would hold this task; it gets the same time as any frame.
    timeout(limits.send_timeout, socket.send(frame)).await.ok();
}

/// Forwards every announcement already queued; false if the client is gone or too slow.
async fn drain(
    socket: &mut WebSocket,
    limits: &SyncLimits,
    caller: &Caller,
    client: &mut Client,
    announced: &mut broadcast::Receiver<Arc<Announced>>,
) -> bool {
    loop {
        match announced.try_recv() {
            Ok(next) => {
                if !forward(socket, limits, caller, client, &next).await {
                    return false;
                }
            }
            Err(TryRecvError::Empty) => return true,
            Err(TryRecvError::Lagged(_)) => {
                close_slow(socket, limits).await;
                return false;
            }
            Err(TryRecvError::Closed) => return false,
        }
    }
}

/// One announcement to the client: nothing before its bootstrap or already in it, else the
/// entities in its groups, so every `syncId` reaches it once and in turn.
async fn forward(
    socket: &mut WebSocket,
    limits: &SyncLimits,
    caller: &Caller,
    client: &mut Client,
    announced: &Announced,
) -> bool {
    if let Some(files) = &announced.files {
        let own = announced.token == caller.token
            && announced
                .mutation
                .as_ref()
                .is_some_and(|batch| client.files_pending.remove(batch));
        if !own
            && client.drives.contains(&files.drive)
            && !send(socket, limits, &ServerMessage::FilesDelta(files.clone())).await
        {
            return false;
        }
    }
    let Some(floor) = client.floor else {
        return true;
    };
    if announced.delta.sync_id <= floor {
        return true;
    }
    let mut delta = Delta {
        sync_id: announced.delta.sync_id,
        mutation: None,
        entities: announced.delta.entities.clone(),
    };
    let own = announced
        .mutation
        .as_ref()
        .filter(|mutation| announced.token == caller.token && client.pending.remove(*mutation));
    match own {
        Some(mutation) => delta.mutation = Some(mutation.clone()),
        None => delta.entities.retain(|versioned| client.keeps(versioned)),
    }
    send(socket, limits, &ServerMessage::Delta(delta)).await
}

async fn handle(
    socket: &mut WebSocket,
    limits: &SyncLimits,
    project: &Project,
    caller: &Caller,
    client: &mut Client,
    message: Message,
) -> bool {
    let text = match message {
        Message::Text(text) => text,
        Message::Close(_) => return false,
        Message::Ping(_) | Message::Pong(_) => return true,
        Message::Binary(_) => {
            let refusal = Refusal::bad_request("messages are JSON text frames");
            return send(socket, limits, &refused(None, refusal)).await;
        }
    };
    let message = match serde_json::from_str::<ClientMessage>(text.as_str()) {
        Ok(message) => message,
        Err(err) => {
            let refusal = Refusal::bad_request(format!("the message: {err}"));
            return send(socket, limits, &refused(None, refusal)).await;
        }
    };
    match message {
        ClientMessage::Bootstrap { sync_id, groups } => {
            // A group the client did not have yet is read whole: what changed since its
            // `syncId` says nothing of entities it never held.
            let widened = groups.iter().any(|group| !client.groups.contains(group));
            let since = if widened { None } else { sync_id };
            let read = match project.bootstrap(since).await {
                Ok(read) => read,
                Err(refusal) => return send(socket, limits, &refused(None, refusal)).await,
            };
            client.groups = groups;
            client.floor = Some(read.sync_id);
            let entities: Vec<Versioned> = read
                .entities
                .into_iter()
                .filter(|versioned| client.keeps(versioned))
                .collect();
            let answer = if read.full {
                ServerMessage::Snapshot {
                    sync_id: read.sync_id,
                    entities,
                }
            } else {
                ServerMessage::Since {
                    sync_id: read.sync_id,
                    entities,
                }
            };
            send(socket, limits, &answer).await
        }
        ClientMessage::FileUpload(chunk) => {
            let id = chunk.batch.clone();
            match client.staging.add(chunk) {
                Ok(()) => true,
                Err(refusal) => send(socket, limits, &refused(Some(id), refusal)).await,
            }
        }
        ClientMessage::Files(mut batch) => {
            let id = batch.batch.clone();
            let drive = batch.drive;
            match client.staging.take(&id) {
                Ok(staged) => batch.changes.extend(staged),
                Err(refusal) => {
                    return send(socket, limits, &refused(Some(id), refusal)).await;
                }
            }
            client.files_pending.insert(id.clone());
            match project.write(caller.clone(), Work::Files(batch)).await {
                Ok(Done::Files(done)) => {
                    client.drives.insert(drive);
                    // A batch that wrote nothing is announced to no one.
                    if !done.written {
                        client.files_pending.remove(&id);
                    }
                    send(socket, limits, &ServerMessage::Files(done.answer)).await
                }
                Ok(_) => {
                    client.files_pending.remove(&id);
                    let refusal = Refusal::internal("a batch of files wrote something else");
                    send(socket, limits, &refused(Some(id), refusal)).await
                }
                Err(refusal) => {
                    client.files_pending.remove(&id);
                    send(socket, limits, &refused(Some(id), refusal)).await
                }
            }
        }
        ClientMessage::FilesPage(request) => {
            let answer = match project.files_page(caller, request).await {
                Ok(page) => ServerMessage::FilesPage(page),
                Err(refusal) => refused(None, refusal),
            };
            send(socket, limits, &answer).await
        }
        ClientMessage::FileChunk(request) => {
            let answer = match project.file_chunk(caller, request).await {
                Ok(chunk) => ServerMessage::FileChunk(chunk),
                Err(refusal) => refused(None, refusal),
            };
            send(socket, limits, &answer).await
        }
        ClientMessage::Mutate { mutation, command } => {
            if client.floor.is_none() {
                let refusal = Refusal::bad_request("bootstrap before mutating");
                return send(socket, limits, &refused(Some(mutation), refusal)).await;
            }
            client.pending.insert(mutation.clone());
            let work = Work::Mutate {
                mutation: mutation.clone(),
                command,
            };
            match project.write(caller.clone(), work).await {
                // Confirmed by its announcement, queued before this answer.
                Ok(Done::Written(_)) => true,
                Ok(Done::Replayed(written)) => {
                    client.pending.remove(&mutation);
                    let delta = Delta {
                        sync_id: written.sync_id,
                        mutation: Some(mutation),
                        entities: written.entities,
                    };
                    send(socket, limits, &ServerMessage::Delta(delta)).await
                }
                Ok(
                    Done::Allocated(_)
                    | Done::Saved(_)
                    | Done::Files(_)
                    | Done::Logged { .. }
                    | Done::Imported { .. }
                    | Done::Claimed { .. }
                    | Done::Leased { .. }
                    | Done::Expired(_)
                    | Done::Released(_),
                ) => {
                    client.pending.remove(&mutation);
                    let refusal = Refusal::internal("a mutation wrote something else");
                    send(socket, limits, &refused(Some(mutation), refusal)).await
                }
                Err(refusal) => {
                    client.pending.remove(&mutation);
                    send(socket, limits, &refused(Some(mutation), refusal)).await
                }
            }
        }
    }
}
