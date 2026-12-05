//! A project server started in the test process on a temporary directory (DEC-0109):
//! tests of the client, and of the commands, talk to the real server, with no fake.

use std::sync::Arc;

use minifactory_cli::client::Client;
use minifactory_protocol::TokenKind;
use minifactory_server::Server;
use tempfile::TempDir;

pub struct Served {
    _dir: TempDir,
    pub url: String,
    pub server: Arc<Server>,
    /// Serves until the test ends.
    _runtime: tokio::runtime::Runtime,
}

impl Served {
    /// A server with the project `slug`.
    pub fn start(slug: &str) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        Server::init(&data).unwrap();
        let server = Arc::new(Server::open(&data).unwrap());
        server.create_project(slug, None).unwrap();
        let runtime = tokio::runtime::Runtime::new().unwrap();
        let listener = runtime
            .block_on(tokio::net::TcpListener::bind("127.0.0.1:0"))
            .unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        runtime.spawn(minifactory_server::http::serve_plain(
            listener,
            Arc::clone(&server),
            std::future::pending(),
        ));
        Self {
            _dir: dir,
            url,
            server,
            _runtime: runtime,
        }
    }

    /// The secret of a new token of `kind` that reaches `slug`.
    pub fn token(&self, kind: TokenKind, slug: &str) -> String {
        self.server
            .mint(kind, "test", &[slug.to_owned()], None)
            .unwrap()
            .token
    }

    pub fn client(&self, slug: &str, token: &str) -> Client {
        Client::new(&self.url, slug, token).unwrap()
    }
}
