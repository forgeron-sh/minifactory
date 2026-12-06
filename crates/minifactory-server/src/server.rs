//! The server: its data directory, its projects and the tokens that reach them (DEC-0104).
//!
//! ```text
//! <data>/server.sqlite          projects and tokens (only each token's SHA-256)
//! <data>/server.toml            where `serve` listens, and its certificate
//! <data>/projects/<slug>/       one project, as `Project` lays it out
//! ```

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use minifactory_protocol::{Job, JobScope, Minted, Refusal, TokenKind};
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};

use crate::change_flow;
use crate::checks_flow::{self, ChecksSettings};
use crate::code::CodeBackend;
use crate::db;
use crate::error::ServerError;
use crate::issues_flow;
use crate::merge_flow;
use crate::project::Project;
use crate::sync::SyncLimits;
use crate::writer::Caller;

const DATABASE: &str = "server.sqlite";
pub const CONFIG: &str = "server.toml";
const PROJECTS: &str = "projects";

/// How often a project's closed days are compacted: compaction does nothing while no day
/// has closed, so an hourly tick costs a directory listing.
const COMPACT_EVERY: std::time::Duration = std::time::Duration::from_secs(3600);

/// What `init` writes as `server.toml`.
const DEFAULT_CONFIG: &str = r#"# Where `minifactory-server serve` listens. Plain HTTP is served only on a loopback
# address, behind a reverse proxy; anywhere else give a certificate and its key, since
# tokens travel in every request (DEC-0104). Paths are relative to this directory.
listen = "127.0.0.1:8080"

# [tls]
# cert = "cert.pem"
# key = "key.pem"

# The GitHub App the server opens and merges changes as (DEC-0102, DEC-0107), for the
# projects created with a repository. The key is a PEM file kept beside this one: whoever
# controls this server can merge on the repository through it.
# [github]
# app_id = 123456
# installation_id = 7890123
# private_key = "github-app.pem"
# The secret of the webhook the App sends to https://<this server>/p/<project>/github
# (check_run, check_suite and pull_request events). Without it the route is off.
# webhook_secret = "a long random string"
# Seconds between reads of the checks, for a server GitHub cannot reach.
# poll = 30

# What a project's changes are gated on is a Setting of the project (`gating_workflow`).
"#;

/// A token the server knows, as a request presents it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub id: String,
    pub kind: TokenKind,
    /// The projects it reaches; every project for the owner.
    pub projects: Vec<String>,
    /// What a job token is scoped to; none for any other kind.
    pub scope: Option<JobScope>,
}

impl Token {
    pub fn caller(&self) -> Caller {
        Caller {
            token: self.id.clone(),
            kind: self.kind,
            scope: self.scope,
        }
    }
}

pub struct Server {
    sync: SyncLimits,
    data: PathBuf,
    database: Mutex<Connection>,
    projects: Mutex<HashMap<String, Arc<Project>>>,
    /// The code host the server opens changes on, if the configuration names one.
    code: Option<Arc<dyn CodeBackend>>,
    checks: ChecksSettings,
    /// The time between two sweeps of each project (MIS-0251).
    sweep: Duration,
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|since| i64::try_from(since.as_secs()).ok())
        .unwrap_or(0)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn random(length: usize) -> Result<Vec<u8>, Refusal> {
    let mut bytes = vec![0; length];
    getrandom::fill(&mut bytes)
        .map_err(|err| Refusal::internal(format!("no randomness for a token: {err}")))?;
    Ok(bytes)
}

/// The only form of a token the server keeps (DEC-0108): tokens are 256 random bits, not
/// passwords, so a plain hash is enough.
fn hash(token: &str) -> String {
    hex(&Sha256::digest(token.as_bytes()))
}

fn sql(err: rusqlite::Error) -> Refusal {
    Refusal::internal(err.to_string())
}

/// A project's name in its URL: lowercase letters, digits and dashes, from a letter or a
/// digit, at most 64.
pub fn check_slug(slug: &str) -> Result<(), Refusal> {
    let valid = !slug.is_empty()
        && slug.len() <= 64
        && slug
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !slug.starts_with('-');
    if valid {
        Ok(())
    } else {
        Err(Refusal::bad_request(format!(
            "{slug:?} is no project name: use 1 to 64 lowercase letters, digits and dashes"
        )))
    }
}

fn kind_of(text: &str) -> Result<TokenKind, Refusal> {
    match text {
        "owner" => Ok(TokenKind::Owner),
        "human" => Ok(TokenKind::Human),
        "runner" => Ok(TokenKind::Runner),
        "job" => Ok(TokenKind::Job),
        other => Err(Refusal::internal(format!("unknown token kind {other:?}"))),
    }
}

impl Server {
    /// Creates a data directory and mints the owner token, returned once. A directory
    /// that exists and is not empty is refused, and nothing is written in it.
    pub fn init(data: &Path) -> Result<Minted, ServerError> {
        if data.exists() {
            let mut entries = fs::read_dir(data).map_err(ServerError::io(data))?;
            if entries.next().is_some() {
                return Err(ServerError::Refused(format!(
                    "{} is not empty: init writes nothing there",
                    data.display()
                )));
            }
        }
        let projects = data.join(PROJECTS);
        fs::create_dir_all(&projects).map_err(ServerError::io(&projects))?;
        let config = data.join(CONFIG);
        fs::write(&config, DEFAULT_CONFIG).map_err(ServerError::io(&config))?;
        let server = Self::open(data)?;
        server
            .mint(TokenKind::Owner, "owner", &[], None)
            .map_err(|refusal| ServerError::Refused(refusal.to_string()))
    }

    /// Opens a data directory made by [`Server::init`].
    pub fn open(data: &Path) -> Result<Self, ServerError> {
        if !data.join(PROJECTS).is_dir() {
            return Err(ServerError::Refused(format!(
                "{} is no server data directory: run minifactory-server init first",
                data.display()
            )));
        }
        let database = db::open_writer(&data.join(DATABASE), db::SERVER)?;
        Ok(Self {
            sync: SyncLimits::default(),
            data: data.to_owned(),
            database: Mutex::new(database),
            projects: Mutex::new(HashMap::new()),
            code: None,
            checks: ChecksSettings::default(),
            sweep: crate::sweep::DEFAULT_EVERY,
        })
    }

    /// Replaces the sync WebSocket's timings, before the server is shared.
    pub fn set_sync_limits(&mut self, limits: SyncLimits) {
        self.sync = limits;
    }

    /// Gives the server a code host, before it is shared: each project that names a
    /// repository then gets the changes its missions are waiting for.
    pub fn set_code_backend(&mut self, backend: Arc<dyn CodeBackend>) {
        self.code = Some(backend);
    }

    /// How the checks of changes are read, before the server is shared.
    /// Sets the time between two sweeps of each project.
    pub fn set_sweep(&mut self, every: Duration) {
        self.sweep = every;
    }

    /// Opens every project, so that each one's sweep runs from the start and not from
    /// the first request that reaches it.
    pub fn open_projects(&self) -> Result<(), Refusal> {
        let slugs: Vec<String> = {
            let database = self.database()?;
            let mut statement = database
                .prepare("SELECT slug FROM projects ORDER BY slug")
                .map_err(sql)?;
            statement
                .query_map([], |row| row.get(0))
                .map_err(sql)?
                .collect::<Result<_, _>>()
                .map_err(sql)?
        };
        for slug in slugs {
            self.project(&slug)?;
        }
        Ok(())
    }

    pub fn set_checks(&mut self, checks: ChecksSettings) {
        self.checks = checks;
    }

    pub fn checks(&self) -> &ChecksSettings {
        &self.checks
    }

    pub fn code(&self) -> Option<&Arc<dyn CodeBackend>> {
        self.code.as_ref()
    }

    /// The repository a project's code is on, if it names one.
    pub fn repository(&self, slug: &str) -> Result<Option<String>, Refusal> {
        self.database()?
            .query_row(
                "SELECT repository FROM projects WHERE slug = ?1",
                [slug],
                |row| row.get(0),
            )
            .map_err(sql)
    }

    pub fn sync_limits(&self) -> SyncLimits {
        self.sync
    }

    pub fn data(&self) -> &Path {
        &self.data
    }

    fn database(&self) -> Result<MutexGuard<'_, Connection>, Refusal> {
        self.database
            .lock()
            .map_err(|_| Refusal::internal("the server's database is poisoned"))
    }

    fn project_dir(&self, slug: &str) -> PathBuf {
        self.data.join(PROJECTS).join(slug)
    }

    fn project_exists(connection: &Connection, slug: &str) -> Result<bool, Refusal> {
        connection
            .prepare_cached("SELECT 1 FROM projects WHERE slug = ?1")
            .and_then(|mut statement| statement.exists([slug]))
            .map_err(sql)
    }

    pub fn create_project(&self, slug: &str, repository: Option<&str>) -> Result<(), Refusal> {
        check_slug(slug)?;
        let database = self.database()?;
        if Self::project_exists(&database, slug)? {
            return Err(Refusal::bad_request(format!(
                "project {slug} already exists"
            )));
        }
        Project::create(&self.project_dir(slug))
            .map_err(|err| Refusal::internal(err.to_string()))?;
        database
            .execute(
                "INSERT INTO projects (slug, repository, created) VALUES (?1, ?2, ?3)",
                params![slug, repository, now()],
            )
            .map(drop)
            .map_err(sql)
    }

    /// Mints a token and returns its secret, which is not kept.
    pub fn mint(
        &self,
        kind: TokenKind,
        name: &str,
        projects: &[String],
        created_by: Option<&str>,
    ) -> Result<Minted, Refusal> {
        let mut database = self.database()?;
        let tx = database.transaction().map_err(sql)?;
        let minted = Self::mint_in(&tx, kind, name, projects, created_by)?;
        tx.commit().map_err(sql)?;
        Ok(minted)
    }

    fn mint_in(
        tx: &rusqlite::Transaction<'_>,
        kind: TokenKind,
        name: &str,
        projects: &[String],
        created_by: Option<&str>,
    ) -> Result<Minted, Refusal> {
        let reached: &[String] = match kind {
            TokenKind::Owner => &[],
            TokenKind::Human | TokenKind::Runner => projects,
            // A job token is minted by a claim, for the claim's project only.
            TokenKind::Job => {
                return Err(Refusal::bad_request(
                    "a job token is minted by a claim, not on request",
                ));
            }
        };
        for slug in reached {
            if !Self::project_exists(tx, slug)? {
                return Err(Refusal::not_found(format!("project {slug} does not exist")));
            }
        }
        let id = format!("tok_{}", hex(&random(8)?));
        let token = format!("mf_{}", hex(&random(32)?));
        tx.execute(
            "INSERT INTO tokens (id, kind, name, hash, created_by, created) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, kind.as_str(), name, hash(&token), created_by, now()],
        )
        .map_err(sql)?;
        for slug in reached {
            tx.execute(
                "INSERT INTO token_projects (token, slug) VALUES (?1, ?2)",
                params![id, slug],
            )
            .map_err(sql)?;
        }
        Ok(Minted { id, token })
    }

    /// Mints the token of a job a claim handed out: it reaches the project the job is
    /// in, scoped to the job's mission and session. A claim whose token cannot be minted
    /// is left to its lease, which puts the job back.
    pub fn mint_job(&self, slug: &str, job: &Job) -> Result<Minted, Refusal> {
        let mut database = self.database()?;
        let tx = database.transaction().map_err(sql)?;
        let id = format!("tok_{}", hex(&random(8)?));
        let token = format!("mf_{}", hex(&random(32)?));
        tx.execute(
            "INSERT INTO tokens (id, kind, name, hash, created_by, created) VALUES (?1, 'job', ?2, ?3, NULL, ?4)",
            params![id, format!("job {} of {slug}", job.id), hash(&token), now()],
        )
        .map_err(sql)?;
        tx.execute(
            "INSERT INTO token_projects (token, slug) VALUES (?1, ?2)",
            params![id, slug],
        )
        .map_err(sql)?;
        tx.execute(
            "INSERT INTO token_jobs (token, slug, job, mission, session) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                id,
                slug,
                job.id,
                job.mission.map(|mission| mission.to_string()).unwrap_or_default(),
                job.session.to_string()
            ],
        )
        .map_err(sql)?;
        tx.commit().map_err(sql)?;
        Ok(Minted { id, token })
    }

    pub fn revoke(&self, id: &str) -> Result<(), Refusal> {
        let changed = self
            .database()?
            .execute(
                "UPDATE tokens SET revoked = ?2 WHERE id = ?1 AND revoked IS NULL",
                params![id, now()],
            )
            .map_err(sql)?;
        if changed == 0 {
            return Err(Refusal::not_found(format!("no live token {id}")));
        }
        Ok(())
    }

    /// Revokes every owner token and mints a new one: the way back from a lost owner
    /// token, for whoever holds the data directory.
    pub fn owner_reset(&self) -> Result<Minted, Refusal> {
        let mut database = self.database()?;
        // One transaction: a failed mint must not leave the server without an owner.
        let tx = database.transaction().map_err(sql)?;
        tx.execute(
            "UPDATE tokens SET revoked = ?1 WHERE kind = 'owner' AND revoked IS NULL",
            [now()],
        )
        .map_err(sql)?;
        let minted = Self::mint_in(&tx, TokenKind::Owner, "owner", &[], None)?;
        tx.commit().map_err(sql)?;
        Ok(minted)
    }

    /// The token a request presents, from its `Authorization` value. No token, an
    /// unknown one or a revoked one is refused as unauthorized.
    pub fn authenticate(&self, authorization: Option<&str>) -> Result<Token, Refusal> {
        let secret = authorization
            .and_then(|value| value.strip_prefix("Bearer "))
            .map(str::trim)
            .filter(|secret| !secret.is_empty())
            .ok_or_else(|| Refusal::unauthorized("no token: send Authorization: Bearer <token>"))?;
        let database = self.database()?;
        let row: Option<(String, String, Option<i64>)> = database
            .prepare_cached("SELECT id, kind, revoked FROM tokens WHERE hash = ?1")
            .and_then(|mut statement| {
                statement
                    .query_row([hash(secret)], |row| {
                        Ok((row.get(0)?, row.get(1)?, row.get(2)?))
                    })
                    .optional()
            })
            .map_err(sql)?;
        let (id, kind, revoked) = row.ok_or_else(|| Refusal::unauthorized("unknown token"))?;
        if revoked.is_some() {
            return Err(Refusal::unauthorized(format!("token {id} is revoked")));
        }
        let kind = kind_of(&kind)?;
        let projects = database
            .prepare_cached("SELECT slug FROM token_projects WHERE token = ?1 ORDER BY slug")
            .and_then(|mut statement| {
                statement
                    .query_map([&id], |row| row.get(0))?
                    .collect::<Result<Vec<String>, _>>()
            })
            .map_err(sql)?;
        let scope = if kind == TokenKind::Job {
            database
                .prepare_cached("SELECT job, mission, session FROM token_jobs WHERE token = ?1")
                .and_then(|mut statement| {
                    statement
                        .query_row([&id], |row| {
                            Ok((
                                row.get::<_, u64>(0)?,
                                row.get::<_, String>(1)?,
                                row.get::<_, String>(2)?,
                            ))
                        })
                        .optional()
                })
                .map_err(sql)?
                .map(|(job, mission, session)| {
                    let corrupt = |err: minifactory_model::IdError| {
                        Refusal::internal(format!("token {id}: {err}"))
                    };
                    Ok::<_, Refusal>(JobScope {
                        job,
                        // The triage job's token keeps no mission.
                        mission: if mission.is_empty() {
                            None
                        } else {
                            Some(mission.parse().map_err(corrupt)?)
                        },
                        session: session.parse().map_err(corrupt)?,
                    })
                })
                .transpose()?
        } else {
            None
        };
        Ok(Token {
            id,
            kind,
            projects,
            scope,
        })
    }

    /// The token, if it reaches project `slug`: the owner reaches every project, any
    /// other token the projects it was minted for.
    pub fn authorize(&self, authorization: Option<&str>, slug: &str) -> Result<Token, Refusal> {
        let token = self.authenticate(authorization)?;
        let reaches = match token.kind {
            TokenKind::Owner => true,
            TokenKind::Human | TokenKind::Runner | TokenKind::Job => {
                token.projects.iter().any(|p| p == slug)
            }
        };
        if !reaches {
            return Err(Refusal::forbidden(format!(
                "token {} does not reach project {slug}",
                token.id
            )));
        }
        Ok(token)
    }

    /// The token, if it is the owner's.
    pub fn authorize_owner(&self, authorization: Option<&str>) -> Result<Token, Refusal> {
        let token = self.authenticate(authorization)?;
        match token.kind {
            TokenKind::Owner => Ok(token),
            TokenKind::Human | TokenKind::Runner | TokenKind::Job => {
                Err(Refusal::forbidden(format!(
                    "token {} is not the owner's: only the owner creates projects and mints tokens",
                    token.id
                )))
            }
        }
    }

    /// A project, opened on first use: its writer thread runs from then on.
    pub fn project(&self, slug: &str) -> Result<Arc<Project>, Refusal> {
        let mut projects = self
            .projects
            .lock()
            .map_err(|_| Refusal::internal("the projects' table is poisoned"))?;
        if let Some(project) = projects.get(slug) {
            return Ok(Arc::clone(project));
        }
        let repository: Option<String> = {
            let database = self.database()?;
            if !Self::project_exists(&database, slug)? {
                return Err(Refusal::not_found(format!("project {slug} does not exist")));
            }
            database
                .query_row(
                    "SELECT repository FROM projects WHERE slug = ?1",
                    [slug],
                    |row| row.get(0),
                )
                .map_err(sql)?
        };
        let project = Arc::new(
            Project::open(slug, &self.project_dir(slug))
                .map_err(|err| Refusal::internal(err.to_string()))?,
        );
        if tokio::runtime::Handle::try_current().is_ok() {
            crate::warehouse::compact_every(Arc::clone(&project), COMPACT_EVERY);
        }
        // Without a runtime there is nothing to run the flow on: a command line that
        // only reads the project does not need it.
        if tokio::runtime::Handle::try_current().is_ok() {
            crate::sweep::tick(Arc::clone(&project), self.sweep);
        }
        if let (Some(backend), Some(repository), Ok(_)) = (
            &self.code,
            repository,
            tokio::runtime::Handle::try_current(),
        ) {
            if let Some(every) = self.checks.poll {
                checks_flow::poll(
                    Arc::clone(&project),
                    Arc::clone(backend),
                    repository.clone(),
                    every,
                );
            }
            merge_flow::watch(
                Arc::clone(&project),
                Arc::clone(backend),
                repository.clone(),
                self.checks.poll,
            );
            change_flow::watch(
                Arc::clone(&project),
                Arc::clone(backend),
                repository.clone(),
            );
            issues_flow::watch(Arc::clone(&project), Arc::clone(backend), repository);
        }
        projects.insert(slug.to_owned(), Arc::clone(&project));
        Ok(project)
    }
}
