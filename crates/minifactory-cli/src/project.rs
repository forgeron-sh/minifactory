//! `minifactory project add` and `minifactory login`: which server a repository is a
//! project of, and the token that reaches it (DEC-0109).

use std::io::Read;

mod transfer;

pub use transfer::{export, import};

use anyhow::Result;
use serde_json::json;

use crate::failure::Failure;
use crate::output::Output;
use minifactory_cli::client::{Client, ClientError};
use minifactory_cli::connection::{self, ProjectUrl, SERVER_KEY, TOKEN_VARIABLE};

fn unreachable_fix(url: &str) -> Option<String> {
    Some(format!(
        "start the server, or check the address; minifactory project add {url} again"
    ))
}

/// Checks that `client` reaches a Minifactory server of this CLI's protocol and a project
/// the token may read. Nothing is written by it.
fn check(client: &Client, what: &str, url: &str) -> Result<(), Failure> {
    client.health().map_err(|err| match err {
        ClientError::Unreachable { .. } => Failure::new(what, &err, unreachable_fix(url)),
        ClientError::NotAServer { .. } | ClientError::Refused(_) | ClientError::Bad(_) => {
            Failure::new(
                what,
                &err,
                Some("give the address of a Minifactory server".to_owned()),
            )
        }
    })?;
    client.sync_id().map(|_| ()).map_err(|err| match err {
        ClientError::Unreachable { .. } => Failure::new(what, &err, unreachable_fix(url)),
        ClientError::NotAServer { .. } => Failure::new(
            what,
            &err,
            Some("give the address of a Minifactory server".to_owned()),
        ),
        ClientError::Refused(_) | ClientError::Bad(_) => Failure::new(
            what,
            &err,
            Some(
                "the server may speak another protocol version, or the token may not reach this project: minifactory login <server>"
                    .to_owned(),
            ),
        ),
    })
}

/// `minifactory project add <url>`: records the project in this repository's git config
/// and in `projects.toml`, once the server answers. Writes nothing otherwise.
pub fn add(address: &str) -> Result<Output> {
    let what = format!("cannot add {address}");
    let url = ProjectUrl::parse(address).map_err(|err| {
        Failure::new(
            &what,
            err,
            Some("minifactory project add http(s)://host[:port]/p/<project>".to_owned()),
        )
    })?;
    let token = connection::token_for(&url.server).map_err(|err| {
        Failure::new(
            &what,
            err,
            Some(format!(
                "minifactory login {}, or set {TOKEN_VARIABLE}",
                url.server
            )),
        )
    })?;
    let client = Client::new(&url.server, &url.project, &token)
        .map_err(|err| Failure::new(&what, err, None))?;
    check(&client, &what, address)?;
    let store = crate::init::open()?;
    store
        .set_config_value(SERVER_KEY, &url.to_string())
        .map_err(|err| Failure::store(&what, &err))?;
    let listed = match store.workdir() {
        Some(root) => {
            let root = root
                .canonicalize()
                .map_err(|err| Failure::new(&what, format!("{}: {err}", root.display()), None))?;
            let file = crate::overview::projects::path()?;
            Some(crate::overview::projects::add(
                &file,
                &url.project,
                &root,
                &url.server,
            )?)
        }
        None => None,
    };
    let line = format!("project {url}");
    let human = vec![crate::ui::ok(&format!("project  {url}"))];
    Ok(Output::new(
        vec![line],
        json!({ "server": url.server, "project": url.project, "listed": listed }),
    )
    .with_human(human))
}

/// `minifactory login <url>`: keeps the token read from stdin for the server of `address`.
/// An address with a project checks the token against that project first.
pub fn login(address: &str) -> Result<Output> {
    let what = format!("cannot log in to {address}");
    let server = connection::server_of(address).map_err(|err| Failure::new(&what, err, None))?;
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .map_err(|err| Failure::new(&what, format!("cannot read the token: {err}"), None))?;
    let token = text.trim();
    if token.is_empty() {
        return Err(Failure::new(
            &what,
            "stdin holds no token",
            Some(format!("echo <token> | minifactory login {server}")),
        )
        .into());
    }
    match ProjectUrl::parse(address) {
        Ok(url) => {
            let client = Client::new(&url.server, &url.project, token)
                .map_err(|err| Failure::new(&what, err, None))?;
            check(&client, &what, address)?;
        }
        Err(_) => {
            let client =
                Client::new(&server, "-", token).map_err(|err| Failure::new(&what, err, None))?;
            client
                .health()
                .map_err(|err| Failure::new(&what, err, unreachable_fix(address)))?;
        }
    }
    connection::store_token(&server, token).map_err(|err| Failure::new(&what, err, None))?;
    Ok(
        Output::new(vec![format!("login {server}")], json!({ "server": server }))
            .with_human(vec![crate::ui::ok(&format!("token kept  {server}"))]),
    )
}
