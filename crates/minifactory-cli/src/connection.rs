//! Which server a repository is a project of, and the token that reaches it (DEC-0109).
//!
//! The project's address is recorded in the repository's own git config as
//! `minifactory.server`, in the form `https://host[:port]/p/<project>`. The token is
//! never in the repository: an agent passes it in `MINIFACTORY_TOKEN`, a human keeps one
//! in the system's credential store with `minifactory login`.

use thiserror::Error;

/// The git config key that records the project's address.
pub const SERVER_KEY: &str = "minifactory.server";

/// The variable an agent passes its token in. It wins over a stored token.
pub const TOKEN_VARIABLE: &str = "MINIFACTORY_TOKEN";

/// The name the credential store files the tokens under.
const SERVICE: &str = "minifactory";

/// A project's address, split.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectUrl {
    /// The server, with no trailing slash: what a token is kept under.
    pub server: String,
    pub project: String,
}

impl std::fmt::Display for ProjectUrl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}/p/{}", self.server, self.project)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ConnectionError {
    #[error("{0:?} is not a project address: expected http(s)://host[:port]/p/<project>")]
    NotAProjectUrl(String),
    #[error("no token for {server}: set {TOKEN_VARIABLE}, or run minifactory login {server}")]
    NoToken { server: String },
    #[error("cannot reach the credential store: {0}")]
    Store(String),
}

impl ProjectUrl {
    /// Reads `http(s)://host[:port]/p/<project>`.
    pub fn parse(text: &str) -> Result<Self, ConnectionError> {
        let bad = || ConnectionError::NotAProjectUrl(text.to_owned());
        let trimmed = text.trim().trim_end_matches('/');
        if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
            return Err(bad());
        }
        let (server, project) = trimmed.rsplit_once("/p/").ok_or_else(bad)?;
        let valid = !project.is_empty()
            && project
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
        if !valid || server.ends_with("//") || server.len() <= "https://".len() - 1 {
            return Err(bad());
        }
        Ok(Self {
            server: server.to_owned(),
            project: project.to_owned(),
        })
    }
}

/// The server of `text`, an address with or without a project: what a login names.
pub fn server_of(text: &str) -> Result<String, ConnectionError> {
    match ProjectUrl::parse(text) {
        Ok(url) => Ok(url.server),
        Err(_) => {
            let trimmed = text.trim().trim_end_matches('/');
            if (trimmed.starts_with("http://") || trimmed.starts_with("https://"))
                && !trimmed.contains("/p/")
            {
                Ok(trimmed.to_owned())
            } else {
                Err(ConnectionError::NotAProjectUrl(text.to_owned()))
            }
        }
    }
}

fn entry(server: &str) -> Result<keyring::Entry, ConnectionError> {
    keyring::Entry::new(SERVICE, server).map_err(|err| ConnectionError::Store(err.to_string()))
}

/// Tokens kept for this process only, by server: a test that runs a server in its own
/// process gives its commands the token of that server without the environment.
static REMEMBERED: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());

/// Uses `token` for `server` in this process, before the credential store.
pub fn remember(server: &str, token: &str) {
    let mut kept = REMEMBERED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    kept.retain(|(known, _)| known != server);
    kept.push((server.to_owned(), token.to_owned()));
}

/// The token to reach `server` with: `MINIFACTORY_TOKEN` when it is set, else the one
/// `login` stored. An agent's variable wins, so a session of an agent never writes with
/// the token of the human whose machine it runs on.
pub fn token_for(server: &str) -> Result<String, ConnectionError> {
    if let Ok(token) = std::env::var(TOKEN_VARIABLE)
        && !token.trim().is_empty()
    {
        return Ok(token.trim().to_owned());
    }
    let remembered = REMEMBERED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .iter()
        .find(|(known, _)| known == server)
        .map(|(_, token)| token.clone());
    if let Some(token) = remembered {
        return Ok(token);
    }
    match entry(server)?.get_password() {
        Ok(token) => Ok(token),
        Err(keyring::Error::NoEntry) => Err(ConnectionError::NoToken {
            server: server.to_owned(),
        }),
        Err(err) => Err(ConnectionError::Store(err.to_string())),
    }
}

/// Keeps `token` for `server` in the system's credential store.
pub fn store_token(server: &str, token: &str) -> Result<(), ConnectionError> {
    entry(server)?
        .set_password(token)
        .map_err(|err| ConnectionError::Store(err.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_address_is_split_into_its_server_and_its_project() {
        let url = ProjectUrl::parse("http://127.0.0.1:7000/p/demo/").unwrap();
        assert_eq!(url.server, "http://127.0.0.1:7000");
        assert_eq!(url.project, "demo");
        assert_eq!(url.to_string(), "http://127.0.0.1:7000/p/demo");
    }

    #[test]
    fn what_is_not_a_project_address_is_refused() {
        for text in [
            "",
            "demo",
            "ftp://host/p/demo",
            "https://host",
            "https://host/p/",
            "https://host/p/a b",
            "https:///p/demo",
        ] {
            assert!(ProjectUrl::parse(text).is_err(), "{text:?}");
        }
    }

    #[test]
    fn a_login_names_a_server_with_or_without_a_project() {
        assert_eq!(server_of("https://host:1/").unwrap(), "https://host:1");
        assert_eq!(server_of("https://host/p/demo").unwrap(), "https://host");
        assert!(server_of("host").is_err());
    }
}
