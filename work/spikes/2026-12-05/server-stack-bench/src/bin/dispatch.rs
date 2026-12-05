// Cost of decoding, dispatching and answering one mutation: GraphQL
// (async-graphql) against a serde-tagged enum of the protocol crate.
use async_graphql::{EmptySubscription, Object, Schema, SimpleObject};
use serde::{Deserialize, Serialize};
use std::time::Instant;

const N: u32 = 200_000;

#[derive(SimpleObject, Serialize)]
struct Delta {
    sync_id: i64,
    entity: String,
    kind: String,
    version: i64,
}

fn apply(id: &str, to: &str, version: i64) -> Delta {
    Delta { sync_id: 42, entity: id.to_owned(), kind: format!("transition:{to}"), version: version + 1 }
}

struct Query;
#[Object]
impl Query {
    async fn ping(&self) -> i32 {
        1
    }
}
struct Mutation;
#[Object]
impl Mutation {
    async fn transition(&self, id: String, to: String, version: i64) -> Delta {
        apply(&id, &to, version)
    }
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
enum Command {
    Transition { id: String, to: String, version: i64 },
    Comment { id: String, body: String },
}

#[derive(Deserialize)]
struct Mutate {
    client_mutation_id: String,
    command: Command,
}

#[derive(Serialize)]
struct Answer<'a> {
    client_mutation_id: &'a str,
    delta: Delta,
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let schema = Schema::build(Query, Mutation, EmptySubscription).finish();
    let gql = r#"{"query":"mutation T($id: String!, $to: String!, $v: Int!) { transition(id: $id, to: $to, version: $v) { syncId entity kind version } }","variables":{"id":"MIS-0042","to":"running","v":3}}"#;
    for _ in 0..1000 {
        let req: async_graphql::Request = serde_json::from_str(gql).unwrap();
        let _ = serde_json::to_string(&schema.execute(req).await).unwrap();
    }
    let t = Instant::now();
    let mut bytes = 0;
    for _ in 0..N {
        let req: async_graphql::Request = serde_json::from_str(gql).unwrap();
        let out = serde_json::to_string(&schema.execute(req).await).unwrap();
        bytes = out.len();
    }
    let g = t.elapsed().as_nanos() as f64 / N as f64 / 1000.0;
    println!("async-graphql mutation: {g:.2} us/op, request {} B, response {bytes} B", gql.len());

    let raw = r#"{"client_mutation_id":"c-17","command":{"op":"transition","id":"MIS-0042","to":"running","version":3}}"#;
    let t = Instant::now();
    for _ in 0..N {
        let m: Mutate = serde_json::from_str(raw).unwrap();
        let d = match m.command {
            Command::Transition { id, to, version } => apply(&id, &to, version),
            Command::Comment { id, body } => apply(&id, &body, 0),
        };
        let out = serde_json::to_string(&Answer { client_mutation_id: &m.client_mutation_id, delta: d }).unwrap();
        bytes = out.len();
    }
    let s = t.elapsed().as_nanos() as f64 / N as f64 / 1000.0;
    println!("serde enum mutation: {s:.2} us/op, request {} B, response {bytes} B", raw.len());
    println!("ratio: {:.1}x", g / s);
}
