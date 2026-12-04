# C. The limits of the git-refs store, and a factory server on Cloudflare

Research track for DEC-0100 to DEC-0103. Date: 2026-12-04.

Source labels as in `20-event-warehouse.md`: **[vendor]**, **[standard]**, **[independent]**, **[measured]** (run for this research, method below).

---

## 1. What the store does today

- One ref per entity under `refs/minifactory/<type>/<ID>`; every event is a commit whose tree holds the snapshot; one counter ref per type advanced by compare-and-swap on the authority (DEC-0006, DEC-0009).
- Transport is the `git` binary: `push --atomic`, an `ls-remote` before each `sync`, and a fetch of `+refs/minifactory/*` (`crates/minifactory-store/src/transport.rs`).
- DEC-0020 saves and pushes a drive whenever writing stops; DEC-0039 keeps one log ref per session; DEC-0086 adds several review sessions per mission.
- Working estimate for one mission: about 30 refs, 100 commits and 50 pushes (one mission, 4 milestones, 2 fixes, 8 sessions and their 8 logs, 2 drives and their content, a few tickets). This is read from the model, not measured on real use.

## 2. Measurements

[measured] gix 0.90 (the store's version) in a release-built Rust bench, git 2.43, 4 cores, SSD, bare repository. One event is one blob, one tree, one commit and one ref update by compare-and-swap, as `Store::append` does.

| Measure | 1,000 refs | 10,000 refs | 50,000 refs |
| --- | --- | --- | --- |
| Create an entity (gix, in process) | 7,200/s | 10,400/s | 9,200/s |
| Append one event, loose refs | 5,700/s | 5,200/s | 5,000/s |
| Append one event after `pack-refs` | 10,000/s | 8,700/s | 8,700/s |
| List every entity and read its snapshot | 35 ms | 290 ms | 1,530 ms |
| `refs/` folder, loose refs and reflogs | 4 MB | 40 MB | 197 MB |
| `packed-refs` | 77 KB | 770 KB | 3.85 MB |
| First fetch of every ref (file://) | | 1.9 s | 8.4 s |
| No-op fetch (protocol v2) | | 0.19 s | 1.0 s |
| Push of one new ref (file://) | | 0.34 s | 1.18 s |
| Ref advertisement received by that push | | 0.77 MB | 3.85 MB |

- Objects stay small: 154,000 objects for 50,000 entities pack into 12 MB after `git gc` (2.1 s).
- Contention on one ref in one repository (threads, compare-and-swap with retry): 3,970 increments/s for 1 writer, 4,380 for 4, 2,670 for 16, 3,075 for 32. Distinct refs: 12,500 writes/s for 16 writers. Local contention is a non-issue.
- Contention on the authority (each writer a clone: fetch the counter, commit, `push --atomic --force-with-lease`, retry until accepted; remote on the same disk, so no network latency):

| Writers | Numbers/s, empty remote | Numbers/s, remote with 10,000 refs | Failed attempts per number |
| --- | --- | --- | --- |
| 1 | 26.1 | 12.9 | 0 |
| 4 | 21.8 | 11.9 | 1.5 to 2 |
| 8 | 17.0 | 8.9 | 4 |
| 16 | 11.0 | 5.8 | 7.8 |

- An `ls-remote` to github.com took 0.39 to 0.62 s from the test machine, on a repository of 283 refs.
- `minifactory-model` builds unchanged for `wasm32-unknown-unknown` (`cargo check -p minifactory-model --target wasm32-unknown-unknown`).

## 3. Published limits of the authority

- GitHub "Repository limits" [vendor] https://docs.github.com/en/repositories/creating-and-managing-repositories/repository-limits
  - Recommended: 6 pushes per minute per repository; 15 git reads (fetch, clone) per second per repository; 5,000 branches; 10 GB on disk.
  - Enforced: push of 2 GB; object of 100 MB.
  - No published limit on refs outside branches.
- Protocol v2 filters the ref advertisement on fetch; Google measured no-op fetches 3 times faster and 8 times fewer non-pack bytes on repositories with 500,000 refs. It does not cover push. [vendor] https://opensource.googleblog.com/2018/05/introducing-git-protocol-version-2.html
- The store's fetch asks for all of `refs/minifactory/*`, so v2's filter does not help it; every push receives every ref of the repository, about 77 bytes each [measured].
- Reftable (git 2.45 and later) speeds up writing and reading many refs on disk but changes no protocol, and GitHub does not let a user choose its backend. [vendor] https://about.gitlab.com/blog/a-beginners-guide-to-the-git-reftable-format/
- Prior art: Gerrit keeps review in refs (NoteDb) but is itself the server that controls refs, rights and events; git-bug works on ordinary forges with 454 refs in its own repository. [independent] https://nesbitt.io/2026/08/20/issues-in-the-repo.html

## 4. Projection

One year, no archiving, estimates of section 1; 0.4 push per minute per active agent plus the humans' `sync`.

| Scenario | Missions/month | Refs after a year | Advertisement per push or fetch | Pushes/min at peak | Share of the recommended 6/min |
| --- | --- | --- | --- | --- | --- |
| 1 human, 3 agents (DEC-0097) | 60 | 21,600 | 1.7 MB | 1.5 | 25 % |
| 3 humans, 10 agents | 200 | 72,000 | 5.5 MB | 5 | 85 % |
| 10 humans, 40 agents | 800 | 288,000 | 22 MB | 19 | 320 % |

Fixes that keep git: archive a merged mission's entities into one ref (about 3,000 live refs instead of 288,000 in the last row), push at most every 30 to 60 s per agent, allocate numbers without a round trip, keep the state refs in a second repository. They do not give live updates to a view, per-ref access control, or queries.

## 5. Cloudflare, as of 2026-12-04

All [vendor].

| Product | Figures that matter | Source |
| --- | --- | --- |
| Workers Paid | 5 USD/month minimum; 10 M requests and 30 M CPU ms included, then 0.30 USD/M and 0.02 USD/M CPU ms | https://developers.cloudflare.com/workers/platform/pricing/ |
| Durable Objects | 1 M requests/month included, then 0.15 USD/M; incoming WebSocket messages billed 20:1, outgoing free; SQLite: 25 G rows read and 50 M rows written included, then 0.001 and 1.00 USD/M; 5 GB-month included, then 0.20 USD/GB-month; storage billing since January 2026 | https://developers.cloudflare.com/durable-objects/platform/pricing |
| Durable Objects limits | 10 GB per object; soft limit about 1,000 requests/s per object; 8 MB per row; 30 s CPU per request by default, up to 5 min | https://developers.cloudflare.com/durable-objects/platform/limits |
| D1 | 10 GB per database, not raisable; one query at a time; 2 MB per row | https://developers.cloudflare.com/d1/platform/limits |
| R2 | 0.015 USD/GB-month; Class A 4.50 USD/M, Class B 0.36 USD/M; free egress; 10 GB-month free | https://developers.cloudflare.com/r2/pricing |
| Queues | 1 M operations/month included, then 0.40 USD/M | https://developers.cloudflare.com/workers/platform/pricing/ |
| Workflows | 10,000 steps per instance (up to 25,000); sleep up to 365 days; 500,000 steps/month included | https://developers.cloudflare.com/workflows/reference/limits |
| Containers | 375 vCPU-minutes/month included, then 0.000020 USD per vCPU-second (about 0.07 USD per vCPU-hour), plus memory and disk | https://developers.cloudflare.com/workers/platform/pricing/ |
| Deploy to Cloudflare button | clones a public github.com or gitlab.com repository into the user's account, provisions D1, KV, R2, Durable Objects, Queues and more, builds with Workers Builds; a monorepo subfolder must be self-contained; Workflows not listed | https://developers.cloudflare.com/workers/platform/deploy-buttons/ |
| Artifacts | git-speaking versioned storage on one Durable Object per repository; open beta since 2026-10-01; 1 GB per new repository; 0.15 USD per 1,000 operations, 0.50 USD/GB-month | https://developers.cloudflare.com/changelog/product/artifacts/ |
| workers-rs | Durable Objects with SQLite in Rust; RPC experimental, D1 alpha; R2, WebSocket hibernation and Workflows not documented | https://cdn.jsdelivr.net/gh/cloudflare/workers-rs@main/README.md |

Estimated bill after one year (1,000 API calls, 100 events, 8 logs of 1 MB and 2 drives of 10 MB per mission): 0 to 5 USD/month for the first scenario, about 6 for the second, about 10 for the third, mostly the plan and R2.

## 6. Sync engines

- Linear's client keeps an object graph in memory and in IndexedDB, one table per model; a global, increasing `lastSyncId` dates the database; bootstrap is full, partial by sync group, or lazy; a change applies locally, is queued (also in IndexedDB) and sent as a GraphQL mutation, and is rolled back if the server refuses; the server totally orders transactions and broadcasts numbered delta packets over WebSocket to every client, the author included. [independent, reverse engineering] https://github.com/wzhudev/reverse-linear-sync-engine ; talk: https://linear.app/now/scaling-the-linear-sync-engine
- LiveStore: event-sourced, with a Cloudflare sync backend (`@livestore/sync-cf`) on Durable Objects or D1, WebSocket with hibernation; TypeScript only. [vendor] https://cdn.jsdelivr.net/npm/@livestore/sync-cf@0.4.0/README.md
- Zero (Rocicorp) 1.0 in June 2026: needs Postgres and a zero-cache service. [independent] https://infoq.com/news/2026/06/zero-version-1

## 7. What was not measured

- Volumes per mission are estimates from the model.
- Authority contention was measured on a local remote, so it is an optimistic ceiling; nothing was pushed to GitHub.
- No Cloudflare deployment was made; figures are the published prices and limits.
