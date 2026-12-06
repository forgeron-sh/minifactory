//! The WebSocket a drive watcher talks to the server on (DEC-0117): one request at a time,
//! each answered by the message that names it, with the changes other sessions made to the
//! drive kept for the caller. It connects when first used and again after it was lost, so
//! the caller only sees an error to retry.

use std::collections::VecDeque;
use std::io::ErrorKind;
use std::time::{Duration, Instant};

use minifactory_protocol::{
    ChunkRequest, ClientMessage, FileChunk, FilesAnswer, FilesBatch, FilesDelta, FilesPage,
    FilesRequest, PAGE_BYTES, ServerMessage, UploadChunk, chunk_of, chunks_of, hash_of,
};
use tungstenite::{Error as WsError, Message};

use super::ClientError;
use super::load::Remote;
use super::ws::{self, Socket};

/// How long an answer may take before the connection is given up as lost.
const ANSWER: Duration = Duration::from_secs(60);

pub struct FilesLink {
    url: String,
    slug: String,
    token: String,
    socket: Option<Socket>,
    /// Changes announced by the server, not yet taken.
    announced: VecDeque<FilesDelta>,
}

impl FilesLink {
    pub fn new(url: &str, slug: &str, token: &str) -> Self {
        Self {
            url: url.trim_end_matches('/').to_owned(),
            slug: slug.to_owned(),
            token: token.to_owned(),
            socket: None,
            announced: VecDeque::new(),
        }
    }

    /// Whether a connection is open now.
    pub fn is_open(&self) -> bool {
        self.socket.is_some()
    }

    fn lost(&mut self, cause: impl std::fmt::Display) -> ClientError {
        self.socket = None;
        ClientError::Unreachable {
            url: self.url.clone(),
            cause: cause.to_string(),
        }
    }

    fn open(&mut self) -> Result<&mut Socket, ClientError> {
        if self.socket.is_none() {
            let socket =
                ws::connect(&self.url, &self.slug, &self.token).map_err(|err| self.lost(err))?;
            self.socket = Some(socket);
        }
        self.socket
            .as_mut()
            .ok_or_else(|| ClientError::bad("a connection that was just opened is gone"))
    }

    /// One message in, if one arrives within the socket's poll time. A change announced to
    /// the drive is kept; anything else is handed back.
    fn read(&mut self) -> Result<Option<ServerMessage>, ClientError> {
        let socket = self.open()?;
        match socket.read() {
            Ok(Message::Text(text)) => {
                let message: ServerMessage = serde_json::from_str(text.as_str())
                    .map_err(|err| ClientError::bad(err.to_string()))?;
                match message {
                    ServerMessage::FilesDelta(delta) => {
                        self.announced.push_back(delta);
                        Ok(None)
                    }
                    other => Ok(Some(other)),
                }
            }
            Ok(Message::Close(_)) => Err(self.lost("closed by the server")),
            Ok(Message::Binary(_) | Message::Ping(_) | Message::Pong(_) | Message::Frame(_)) => {
                Ok(None)
            }
            Err(WsError::Io(err))
                if matches!(err.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) =>
            {
                Ok(None)
            }
            Err(err) => Err(self.lost(err)),
        }
    }

    fn send(&mut self, message: &ClientMessage) -> Result<(), ClientError> {
        let text =
            serde_json::to_string(message).map_err(|err| ClientError::bad(err.to_string()))?;
        let sent = self.open()?.send(Message::text(text));
        sent.map_err(|err| self.lost(err))
    }

    /// Sends `message` and waits for the message `take` accepts. A refusal naming nothing or
    /// `id` is the answer, as an error.
    fn ask<T>(
        &mut self,
        message: &ClientMessage,
        id: Option<&str>,
        mut take: impl FnMut(ServerMessage) -> Result<T, ServerMessage>,
    ) -> Result<T, ClientError> {
        self.send(message)?;
        let started = Instant::now();
        loop {
            if started.elapsed() > ANSWER {
                return Err(self.lost("the server did not answer"));
            }
            let Some(received) = self.read()? else {
                continue;
            };
            match take(received) {
                Ok(answer) => return Ok(answer),
                Err(ServerMessage::Refused { mutation, refusal })
                    if mutation.is_none() || mutation.as_deref() == id =>
                {
                    return Err(ClientError::Refused(refusal));
                }
                // An answer to an earlier request, or a message of the entity sync.
                Err(_) => {}
            }
        }
    }

    /// Sends a batch and returns its answer. Sent again with the same id after a lost
    /// connection, it is answered with the first answer and written once.
    ///
    /// A file over a page does not fit the message of a batch: it is sent first, in chunks
    /// the server stages, and joins the batch there.
    pub fn exchange(&mut self, batch: &FilesBatch) -> Result<FilesAnswer, ClientError> {
        let id = batch.batch.clone();
        let mut inline = batch.clone();
        inline.changes.clear();
        for change in &batch.changes {
            match &change.content {
                Some(content) if content.len() > PAGE_BYTES => {
                    let size = u64::try_from(content.len()).unwrap_or(u64::MAX);
                    for index in 0..chunks_of(size) {
                        self.send(&ClientMessage::FileUpload(UploadChunk {
                            batch: id.clone(),
                            path: change.path.clone(),
                            base: change.base,
                            index,
                            chunks: chunks_of(size),
                            size,
                            hash: hash_of(content),
                            content: chunk_of(content, index).to_vec(),
                        }))?;
                    }
                }
                Some(_) | None => inline.changes.push(change.clone()),
            }
        }
        self.ask(
            &ClientMessage::Files(inline),
            Some(&id),
            |message| match message {
                ServerMessage::Files(answer) if answer.batch == id => Ok(answer),
                other => Err(other),
            },
        )
    }

    /// The changes other sessions made to a drive held on this connection, read without
    /// waiting beyond the socket's poll time.
    pub fn announced(&mut self) -> Result<Vec<FilesDelta>, ClientError> {
        if self.socket.is_some() {
            self.read()?;
        }
        Ok(self.announced.drain(..).collect())
    }
}

impl Remote for FilesLink {
    fn page(&mut self, request: FilesRequest) -> Result<FilesPage, ClientError> {
        let drive = request.drive;
        self.ask(
            &ClientMessage::FilesPage(request),
            None,
            |message| match message {
                ServerMessage::FilesPage(page) if page.drive == drive => Ok(page),
                other => Err(other),
            },
        )
    }

    fn chunk(&mut self, request: ChunkRequest) -> Result<FileChunk, ClientError> {
        let (drive, path, index) = (request.drive, request.path.clone(), request.index);
        self.ask(
            &ClientMessage::FileChunk(request),
            None,
            |message| match message {
                ServerMessage::FileChunk(chunk)
                    if chunk.drive == drive && chunk.path == path && chunk.index == index =>
                {
                    Ok(chunk)
                }
                other => Err(other),
            },
        )
    }
}
