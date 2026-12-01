# Fix brief 1 for MIS-0068

Mission MIS-0068, reviewed commit `fba1fda`, round 1 of 3. Item order: 1.1 only.

Everything not listed here is a note in the notebook and is not to be touched in this round. Keep every existing assertion.

### Item 1.1: Count missions, not rows, under NEEDS YOU

- **Blocks because:** the objective says "every count is the number of missions in its section"; the waiting count is the number of rows.
- **Evidence:** at `fba1fda`, on a store with MIS-0001 (review, one question), MIS-0002 (orphan running), MIS-0003 (held), MIS-0010 (held, two open questions): `status` prints `waiting 6`, `view` prints `◆ 6 need you` and `NEEDS YOU · 6`, `view --all` prints `◆ 6 waiting`. Four missions are in the section.
- **Actor:** a human with a held mission that has a question, or a mission that asked several questions, running `status`, `view` or `view --all`.
- **Expected:** on all three screens, the NEEDS YOU count is the number of distinct missions `place` puts under NEEDS YOU, whatever number of rows (questions, held rows, orphan rows) they have; rows are unchanged. Proposed decisions are not missions: say in the code which way they count and make the three screens agree on it. The `waiting` line of `status`, the header, the `NEEDS YOU · N` title and the `view --all` count (plain, human and screen) all use one function.
- **Scope:** `crates/minifactory-cli/src/status.rs`, `crates/minifactory-cli/src/view/model.rs`, `crates/minifactory-cli/src/view/**`, `crates/minifactory-cli/src/overview/**`, `crates/minifactory-cli/tests/cli/status.rs`, `crates/minifactory-cli/tests/cli/overview.rs`, `docs/getting-started.md` if its wording must follow.
- **Proof of done:** write first, failing at `fba1fda`: extend `everything()` in `view/place_tests.rs` with a held mission that has two open questions, and replace the hardcoded `waiting = 3` with the number of expected missions under `Section::Waiting`; the three-screen test must then pass for `status`, the `view` header and title, and `view --all`. Add a unit test that a mission with two questions and one with a question while held each count once. Commands: `cargo test -p minifactory-cli --bin minifactory place_tests`, then `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. The reviewer replays the scratch store in a pty at 80x24.
- **Non-goals:** the phase check on live sessions (NB-NEW-1); the `view --all` guide row (NB-NEW-2).
- **Depends on:** none.
