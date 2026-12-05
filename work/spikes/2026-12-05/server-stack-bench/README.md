# Server stack bench

Measurements behind `docs/research/22-server-stack-benchmark.md`. Standalone crates, outside the workspace.

- `cargo run --release --bin db`: SQLite write and read paths (rusqlite, sqlx).
- `cargo run --release --bin dispatch`: one mutation through async-graphql against a serde enum.
- `cargo run --release --bin transport server` then, in another shell, `cargo run --release --bin transport client`: WebSocket, HTTP and SSE round trips, fan-out, idle memory. `SMALL_BUF=1` on the server sets 4 KB WebSocket buffers.
- `crdt/`: `cargo run --release` writes the same records into Loro, Automerge and yrs.
- `build-times.sh`: clean build time of each crate set, from small crates under `/tmp/bench/deps`.
