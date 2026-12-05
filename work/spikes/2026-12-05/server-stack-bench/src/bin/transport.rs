// Transports on loopback: WebSocket round trip, HTTP request/response,
// HTTP POST answered over SSE, broadcast fan-out, and idle connection memory.
use axum::{
    Router,
    extract::{State, ws::{Message, WebSocket, WebSocketUpgrade}},
    response::sse::{Event, Sse},
    routing::{get, post},
};
use futures_util::{SinkExt, StreamExt};
use std::{sync::Arc, time::{Duration, Instant}};
use tokio::sync::broadcast;

const DELTA: &str = r#"{"sync_id":42,"client_mutation_id":"c-17","events":[{"entity":"MIS-0042","kind":"transition","to":"running","version":4}]}"#;
const MUTATE: &str = r#"{"client_mutation_id":"c-17","command":{"op":"transition","id":"MIS-0042","to":"running","version":3}}"#;

#[derive(Clone)]
struct App {
    tx: Arc<broadcast::Sender<String>>,
}

async fn ws(ws: WebSocketUpgrade, State(app): State<App>) -> axum::response::Response {
    let ws = if std::env::var("SMALL_BUF").is_ok() { ws.read_buffer_size(4096).write_buffer_size(0) } else { ws };
    ws.on_upgrade(move |s| handle(s, app))
}

async fn handle(socket: WebSocket, app: App) {
    let (mut out, mut inp) = socket.split();
    let mut rx = app.tx.subscribe();
    loop {
        tokio::select! {
            m = inp.next() => match m {
                Some(Ok(Message::Text(_))) => { if out.send(Message::Text(DELTA.into())).await.is_err() { return; } }
                Some(Ok(_)) => {}
                _ => return,
            },
            b = rx.recv() => match b {
                Ok(s) => { if out.send(Message::Text(s.into())).await.is_err() { return; } }
                Err(broadcast::error::RecvError::Lagged(_)) => {}
                Err(_) => return,
            }
        }
    }
}

async fn mutate(_body: String) -> &'static str {
    DELTA
}

async fn bcast(State(app): State<App>, _body: String) -> &'static str {
    let _ = app.tx.send(DELTA.to_owned());
    "ok"
}

async fn sse(State(app): State<App>) -> Sse<impl futures_util::Stream<Item = Result<Event, std::convert::Infallible>>> {
    let rx = app.tx.subscribe();
    let s = tokio_stream::wrappers::BroadcastStream::new(rx)
        .filter_map(|m| async move { m.ok().map(|d| Ok(Event::default().data(d))) });
    Sse::new(s)
}

async fn rss() -> String {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    s.lines().find(|l| l.starts_with("VmRSS")).unwrap_or("").split_whitespace().nth(1).unwrap_or("0").to_owned()
}

async fn server(port: u16) {
    let (tx, _) = broadcast::channel(1024);
    let app = App { tx: Arc::new(tx) };
    let r = Router::new()
        .route("/ws", get(ws))
        .route("/mutate", post(mutate))
        .route("/broadcast", post(bcast))
        .route("/sse", get(sse))
        .route("/rss", get(rss))
        .with_state(app);
    let l = tokio::net::TcpListener::bind(("127.0.0.1", port)).await.unwrap();
    axum::serve(l, r).await.unwrap();
}

fn stats(name: &str, mut v: Vec<u128>) {
    v.sort_unstable();
    let p = |q: f64| v[((v.len() as f64 - 1.0) * q) as usize] as f64 / 1000.0;
    println!("{name}: p50 {:.1}us  p99 {:.1}us  ({} samples)", p(0.5), p(0.99), v.len());
}

async fn client(port: u16) {
    let base = format!("http://127.0.0.1:{port}");
    let wsurl = format!("ws://127.0.0.1:{port}/ws");
    let n = 10_000;
    let http = reqwest::Client::new();

    // WebSocket round trip.
    let (mut s, _) = tokio_tungstenite::connect_async(&wsurl).await.unwrap();
    let mut v = vec![];
    for i in 0..n + 500 {
        let t = Instant::now();
        s.send(tokio_tungstenite::tungstenite::Message::Text(MUTATE.into())).await.unwrap();
        s.next().await.unwrap().unwrap();
        if i >= 500 { v.push(t.elapsed().as_nanos()); }
    }
    stats("websocket mutate -> delta", v);
    drop(s);

    // HTTP/1.1 keep-alive request/response.
    let mut v = vec![];
    for i in 0..n + 500 {
        let t = Instant::now();
        http.post(format!("{base}/mutate")).body(MUTATE).send().await.unwrap().text().await.unwrap();
        if i >= 500 { v.push(t.elapsed().as_nanos()); }
    }
    stats("http POST -> response", v);

    // POST whose answer arrives on an SSE stream.
    let mut stream = http.get(format!("{base}/sse")).send().await.unwrap().bytes_stream();
    tokio::time::sleep(Duration::from_millis(100)).await;
    let mut v = vec![];
    for i in 0..n + 500 {
        let t = Instant::now();
        http.post(format!("{base}/broadcast")).body(MUTATE).send().await.unwrap().text().await.unwrap();
        stream.next().await.unwrap().unwrap();
        if i >= 500 { v.push(t.elapsed().as_nanos()); }
    }
    stats("http POST -> delta on SSE", v);
    drop(stream);

    let rss = |h: reqwest::Client, b: String| async move {
        h.get(format!("{b}/rss")).send().await.unwrap().text().await.unwrap().trim().parse::<f64>().unwrap()
    };

    // Fan-out to many idle WebSocket clients, and their memory on the server.
    tokio::time::sleep(Duration::from_millis(300)).await;
    let before = rss(http.clone(), base.clone()).await;
    let conns = 5_000;
    let mut socks = vec![];
    for _ in 0..conns {
        let (s, _) = tokio_tungstenite::connect_async(&wsurl).await.unwrap();
        socks.push(s);
    }
    tokio::time::sleep(Duration::from_millis(500)).await;
    let after = rss(http.clone(), base.clone()).await;
    println!("server RSS for {conns} idle websockets: {:.1} MB, {:.1} KB each", (after - before) / 1024.0, (after - before) / conns as f64);
    let (mut sinks, mut streams): (Vec<_>, Vec<_>) = socks.into_iter().map(|s| s.split()).unzip();
    let mut v = vec![];
    for _ in 0..20 {
        let t = Instant::now();
        http.post(format!("{base}/broadcast")).body("x").send().await.unwrap();
        let mut hs = vec![];
        for st in streams.drain(..) {
            hs.push(tokio::spawn(async move { let mut st = st; st.next().await; st }));
        }
        for h in hs { streams.push(h.await.unwrap()); }
        v.push(t.elapsed().as_nanos());
    }
    stats(&format!("broadcast delta to {conns} websockets, all received"), v);
    for s in sinks.iter_mut() { let _ = s.close().await; }
    drop(sinks);
    drop(streams);

    tokio::time::sleep(Duration::from_millis(500)).await;
    let before = rss(http.clone(), base.clone()).await;
    let mut ss = vec![];
    for _ in 0..conns {
        let c = reqwest::Client::new();
        ss.push(c.get(format!("{base}/sse")).send().await.unwrap().bytes_stream());
    }
    tokio::time::sleep(Duration::from_millis(500)).await;
    let after = rss(http.clone(), base.clone()).await;
    println!("server RSS for {conns} idle SSE streams: {:.1} MB, {:.1} KB each", (after - before) / 1024.0, (after - before) / conns as f64);
}

#[tokio::main]
async fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let port = 3999;
    if mode == "server" {
        server(port).await;
    } else {
        client(port).await;
    }
}
