//! The WebSocket of the sync thread: a TCP stream, wrapped in rustls for https servers,
//! handed to tungstenite. Opened here and not by tungstenite's own connector so the TLS
//! provider stays ring, as for the HTTP client.

use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

use minifactory_protocol::{PROTOCOL_VERSION, VERSION_HEADER};
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, RootCertStore, StreamOwned};
use tungstenite::WebSocket;
use tungstenite::client::IntoClientRequest;

use super::sync::SyncError;

const CONNECT: Duration = Duration::from_secs(10);

/// How long a read waits before the sync thread looks at what it has to send.
pub const POLL: Duration = Duration::from_millis(100);

pub enum Stream {
    Plain(TcpStream),
    Tls(Box<StreamOwned<ClientConnection, TcpStream>>),
}

impl Stream {
    fn tcp(&self) -> &TcpStream {
        match self {
            Stream::Plain(stream) => stream,
            Stream::Tls(stream) => &stream.sock,
        }
    }
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Stream::Plain(stream) => stream.read(buf),
            Stream::Tls(stream) => stream.read(buf),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        match self {
            Stream::Plain(stream) => stream.write(buf),
            Stream::Tls(stream) => stream.write(buf),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Stream::Plain(stream) => stream.flush(),
            Stream::Tls(stream) => stream.flush(),
        }
    }
}

pub type Socket = WebSocket<Stream>;

/// Where `url` (an http or https address) puts the sync endpoint of `slug`, as a ws
/// address, with the host and port to dial and whether TLS is needed.
fn target(url: &str, slug: &str) -> Result<(String, String, u16, bool), SyncError> {
    let (secure, rest) = if let Some(rest) = url.strip_prefix("https://") {
        (true, rest)
    } else if let Some(rest) = url.strip_prefix("http://") {
        (false, rest)
    } else {
        return Err(SyncError::Connect(format!(
            "{url} is not an http or https address"
        )));
    };
    let authority = rest.split('/').next().unwrap_or(rest);
    let (host, port) = match authority.rsplit_once(':') {
        Some((host, port)) => match port.parse::<u16>() {
            Ok(port) => (host, port),
            Err(_) => (authority, if secure { 443 } else { 80 }),
        },
        None => (authority, if secure { 443 } else { 80 }),
    };
    let scheme = if secure { "wss" } else { "ws" };
    Ok((
        format!("{scheme}://{authority}/p/{slug}/sync"),
        host.to_owned(),
        port,
        secure,
    ))
}

#[expect(
    deprecated,
    reason = "ring builds without a C toolchain and keeps the licence set of deny.toml; the client needs no post-quantum key exchange yet"
)]
fn tls(host: &str, tcp: TcpStream) -> Result<Stream, SyncError> {
    let roots = RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    let config =
        ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
            .with_safe_default_protocol_versions()
            .map_err(|err| SyncError::Connect(err.to_string()))?
            .with_root_certificates(roots)
            .with_no_client_auth();
    let name = ServerName::try_from(host.to_owned())
        .map_err(|err| SyncError::Connect(format!("{host}: {err}")))?;
    let connection = ClientConnection::new(Arc::new(config), name)
        .map_err(|err| SyncError::Connect(err.to_string()))?;
    Ok(Stream::Tls(Box::new(StreamOwned::new(connection, tcp))))
}

/// Opens the sync WebSocket of project `slug` on the server at `url`, with the bearer
/// token and the protocol version of every request. Reads then time out after [`POLL`].
pub fn connect(url: &str, slug: &str, token: &str) -> Result<Socket, SyncError> {
    let (address, host, port, secure) = target(url, slug)?;
    let unreachable = |err: &dyn std::fmt::Display| SyncError::Connect(format!("{url}: {err}"));
    let addresses = (host.as_str(), port)
        .to_socket_addrs()
        .map_err(|err| unreachable(&err))?;
    let mut last = None;
    let mut tcp = None;
    for address in addresses {
        match TcpStream::connect_timeout(&address, CONNECT) {
            Ok(stream) => {
                tcp = Some(stream);
                break;
            }
            Err(err) => last = Some(err),
        }
    }
    let tcp = match (tcp, last) {
        (Some(tcp), _) => tcp,
        (None, Some(err)) => return Err(unreachable(&err)),
        (None, None) => return Err(unreachable(&"the name has no address")),
    };
    tcp.set_nodelay(true).map_err(|err| unreachable(&err))?;
    tcp.set_read_timeout(Some(CONNECT))
        .map_err(|err| unreachable(&err))?;
    tcp.set_write_timeout(Some(CONNECT))
        .map_err(|err| unreachable(&err))?;
    let stream = if secure {
        tls(&host, tcp)?
    } else {
        Stream::Plain(tcp)
    };
    let mut request = address
        .into_client_request()
        .map_err(|err| unreachable(&err))?;
    let headers = request.headers_mut();
    headers.insert(
        "authorization",
        format!("Bearer {token}")
            .parse()
            .map_err(|_| SyncError::Connect("a token that is not a header value".to_owned()))?,
    );
    headers.insert(
        VERSION_HEADER,
        PROTOCOL_VERSION
            .to_string()
            .parse()
            .map_err(|_| SyncError::Connect("a version that is not a header value".to_owned()))?,
    );
    let (socket, _) = tungstenite::client(request, stream).map_err(|err| match err {
        tungstenite::HandshakeError::Failure(tungstenite::Error::Http(response)) => {
            SyncError::Connect(format!(
                "{url} answered {} to the sync upgrade",
                response.status()
            ))
        }
        tungstenite::HandshakeError::Failure(err) => unreachable(&err),
        tungstenite::HandshakeError::Interrupted(_) => unreachable(&"the handshake was cut"),
    })?;
    socket
        .get_ref()
        .tcp()
        .set_read_timeout(Some(POLL))
        .map_err(|err| unreachable(&err))?;
    Ok(socket)
}
