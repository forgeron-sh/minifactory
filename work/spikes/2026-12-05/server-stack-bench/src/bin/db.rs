// SQLite access layers under the server's write pattern: one writer, one
// mutation per transaction (read version, append event, upsert snapshot).
use std::time::Instant;

const N: u64 = 20_000;
const ENTITIES: u64 = 500;

fn schema() -> &'static str {
    "CREATE TABLE IF NOT EXISTS events(sync_id INTEGER PRIMARY KEY, entity TEXT NOT NULL, kind TEXT NOT NULL, payload TEXT NOT NULL);
     CREATE TABLE IF NOT EXISTS entities(id TEXT PRIMARY KEY, version INTEGER NOT NULL, body TEXT NOT NULL);"
}

fn payload(i: u64) -> String {
    format!(
        r#"{{"op":"transition","to":"running","by":"coder","note":"mutation number {i} with some realistic text body to weigh about two hundred bytes, like an event of the factory would"}}"#
    )
}

fn rusqlite_conn(path: &std::path::Path, sync: &str) -> rusqlite::Connection {
    let c = rusqlite::Connection::open(path).unwrap();
    c.execute_batch(&format!(
        "PRAGMA journal_mode=WAL; PRAGMA synchronous={sync}; PRAGMA busy_timeout=5000;"
    ))
    .unwrap();
    c.execute_batch(schema()).unwrap();
    c
}

fn rusqlite_mutation(c: &mut rusqlite::Connection, i: u64) {
    let id = format!("MIS-{:04}", i % ENTITIES);
    let tx = c.transaction().unwrap();
    let v: i64 = tx
        .prepare_cached("SELECT version FROM entities WHERE id=?1")
        .unwrap()
        .query_row([&id], |r| r.get(0))
        .unwrap_or(0);
    tx.prepare_cached("INSERT INTO events(entity,kind,payload) VALUES(?1,'transition',?2)")
        .unwrap()
        .execute(rusqlite::params![id, payload(i)])
        .unwrap();
    tx.prepare_cached(
        "INSERT INTO entities(id,version,body) VALUES(?1,?2,?3) ON CONFLICT(id) DO UPDATE SET version=excluded.version, body=excluded.body",
    )
    .unwrap()
    .execute(rusqlite::params![id, v + 1, payload(i)])
    .unwrap();
    tx.commit().unwrap();
}

fn report(name: &str, n: u64, t: std::time::Duration, lat: &mut [u128]) {
    let per_s = n as f64 / t.as_secs_f64();
    if lat.is_empty() {
        println!("{name}: {per_s:.0}/s");
        return;
    }
    lat.sort_unstable();
    let p = |q: f64| lat[((lat.len() as f64 - 1.0) * q) as usize] as f64 / 1000.0;
    println!(
        "{name}: {per_s:.0}/s  p50 {:.1}us  p99 {:.1}us",
        p(0.5),
        p(0.99)
    );
}

fn bench_rusqlite(sync: &str) {
    let dir = tempfile::tempdir().unwrap();
    let mut c = rusqlite_conn(&dir.path().join("p.db"), sync);
    let mut lat = Vec::with_capacity(N as usize);
    let t = Instant::now();
    for i in 0..N {
        let s = Instant::now();
        rusqlite_mutation(&mut c, i);
        lat.push(s.elapsed().as_nanos());
    }
    report(&format!("rusqlite sync={sync}, 1 mutation/tx"), N, t.elapsed(), &mut lat);
}

fn bench_rusqlite_group(sync: &str, group: u64) {
    let dir = tempfile::tempdir().unwrap();
    let mut c = rusqlite_conn(&dir.path().join("p.db"), sync);
    let t = Instant::now();
    let mut i = 0;
    while i < N {
        let tx = c.transaction().unwrap();
        for _ in 0..group {
            let id = format!("MIS-{:04}", i % ENTITIES);
            let v: i64 = tx
                .prepare_cached("SELECT version FROM entities WHERE id=?1")
                .unwrap()
                .query_row([&id], |r| r.get(0))
                .unwrap_or(0);
            tx.prepare_cached("INSERT INTO events(entity,kind,payload) VALUES(?1,'transition',?2)")
                .unwrap()
                .execute(rusqlite::params![id, payload(i)])
                .unwrap();
            tx.prepare_cached("INSERT INTO entities(id,version,body) VALUES(?1,?2,?3) ON CONFLICT(id) DO UPDATE SET version=excluded.version, body=excluded.body").unwrap()
                .execute(rusqlite::params![id, v + 1, payload(i)]).unwrap();
            i += 1;
        }
        tx.commit().unwrap();
    }
    report(&format!("rusqlite sync={sync}, {group} mutations/tx"), N, t.elapsed(), &mut []);
}

// The design of DEC-0104: async handlers send to one writer thread that owns
// the rusqlite connection and answers on a oneshot.
async fn bench_writer_thread(clients: u64) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("p.db");
    let (tx, mut rx) = tokio::sync::mpsc::channel::<(u64, tokio::sync::oneshot::Sender<()>)>(1024);
    let p2 = path.clone();
    let h = std::thread::spawn(move || {
        let mut c = rusqlite_conn(&p2, "NORMAL");
        while let Some((i, done)) = rx.blocking_recv() {
            rusqlite_mutation(&mut c, i);
            let _ = done.send(());
        }
    });
    let per = N / clients;
    let t = Instant::now();
    let mut hs = vec![];
    for k in 0..clients {
        let tx = tx.clone();
        hs.push(tokio::spawn(async move {
            let mut lat = vec![];
            for j in 0..per {
                let s = Instant::now();
                let (o, r) = tokio::sync::oneshot::channel();
                tx.send((k * per + j, o)).await.unwrap();
                r.await.unwrap();
                lat.push(s.elapsed().as_nanos());
            }
            lat
        }));
    }
    let mut lat = vec![];
    for h in hs {
        lat.extend(h.await.unwrap());
    }
    let el = t.elapsed();
    drop(tx);
    h.join().unwrap();
    report(
        &format!("rusqlite writer thread + channel, {clients} async clients"),
        per * clients,
        el,
        &mut lat,
    );
}

async fn bench_sqlx(sync: &str) {
    use sqlx::{Connection, Row};
    let dir = tempfile::tempdir().unwrap();
    let url = format!("sqlite://{}?mode=rwc", dir.path().join("p.db").display());
    let mut c = sqlx::SqliteConnection::connect(&url).await.unwrap();
    sqlx::raw_sql(sqlx::AssertSqlSafe(format!("PRAGMA journal_mode=WAL; PRAGMA synchronous={sync};")))
        .execute(&mut c)
        .await
        .unwrap();
    sqlx::raw_sql(schema()).execute(&mut c).await.unwrap();
    let mut lat = Vec::with_capacity(N as usize);
    let t = Instant::now();
    for i in 0..N {
        let s = Instant::now();
        let id = format!("MIS-{:04}", i % ENTITIES);
        let mut tx = c.begin().await.unwrap();
        let v: i64 = sqlx::query("SELECT version FROM entities WHERE id=?1")
            .bind(&id)
            .fetch_optional(&mut *tx)
            .await
            .unwrap()
            .map(|r| r.get(0))
            .unwrap_or(0);
        sqlx::query("INSERT INTO events(entity,kind,payload) VALUES(?1,'transition',?2)")
            .bind(&id)
            .bind(payload(i))
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::query("INSERT INTO entities(id,version,body) VALUES(?1,?2,?3) ON CONFLICT(id) DO UPDATE SET version=excluded.version, body=excluded.body")
            .bind(&id).bind(v + 1).bind(payload(i)).execute(&mut *tx).await.unwrap();
        tx.commit().await.unwrap();
        lat.push(s.elapsed().as_nanos());
    }
    report(&format!("sqlx sync={sync}, 1 mutation/tx"), N, t.elapsed(), &mut lat);

    // Point reads on the same connection.
    let t = Instant::now();
    for i in 0..N {
        let id = format!("MIS-{:04}", i % ENTITIES);
        let _r = sqlx::query("SELECT version, body FROM entities WHERE id=?1")
            .bind(&id)
            .fetch_one(&mut c)
            .await
            .unwrap();
    }
    report("sqlx point read", N, t.elapsed(), &mut []);
}

fn bench_rusqlite_reads() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = rusqlite_conn(&dir.path().join("p.db"), "NORMAL");
    for i in 0..ENTITIES {
        rusqlite_mutation(&mut c, i);
    }
    let t = Instant::now();
    for i in 0..N {
        let id = format!("MIS-{:04}", i % ENTITIES);
        let _r: (i64, String) = c
            .prepare_cached("SELECT version, body FROM entities WHERE id=?1")
            .unwrap()
            .query_row([&id], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap();
    }
    report("rusqlite point read", N, t.elapsed(), &mut []);
}

#[tokio::main]
async fn main() {
    for sync in ["NORMAL", "FULL"] {
        bench_rusqlite(sync);
        bench_sqlx(sync).await;
    }
    bench_rusqlite_group("FULL", 32);
    bench_writer_thread(1).await;
    bench_writer_thread(40).await;
    bench_rusqlite_reads();
}
