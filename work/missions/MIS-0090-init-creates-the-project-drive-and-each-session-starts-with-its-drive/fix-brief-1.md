# MIS-0090 fix brief 1

- Mission: MIS-0090. Reviewed commit: f9756e5 (code final at 661ff4d). Round 1 of 3.
- Basis: blocking finding 1 of `review.md`, settled on 2026-12-02 by the supervising agent under the human's delegation: option (a). `init` reports what its fetch flagged, exactly as `sync` does. Options (b) and (c) are rejected.
- Items, in working order: 1.1.
- Everything not listed here is a note in the notebook and is not to be touched in this round.
- Keep every existing assertion. The one exception is named in item 1.1: the test that used to read the report from `sync` now reads it from `init`.

### Item 1.1: `init` reports the refs its fetch flagged, as `sync` does

- **Blocks because:** the mission's Notes say "If `Store::fetch` in `init` changes what an existing `sync` test sees beyond kind (3), stop and say why." It did. And normal use gives a wrong result. `Store::report` flags a ref as tampered, a board that cannot be read back or content that cannot be restored only when the same fetch forwarded that ref. `init` now forwards the refs and then drops the `Fetched` report. So a clone that joins later is warned by no command at all: its `init` prints nothing about them, and its first `sync` has nothing left to forward.
- **Evidence:** at 661ff4d, in the original order of `boundary::sync_reports_content_that_cannot_be_restored`. Clone a runs `init`, `drive create` and `sync`. Another hand writes a commit holding a binary `image.png` on the authority's content ref. Then clone b runs `init`, then `sync`:
  ```
  -- init:   init origin …/b/.git
             drive DRV-0001 kept project project
             note merge reads .minifactory/checks.toml, …
  -- sync:   pushed origin
  -- sync --json contents: []
  ```
  At f4a7f7b the same `sync` prints `content refs/minifactory/drive-content/DRV-0001 cannot be restored: … "image.png" holds a NUL byte …`.
- **Actor:** a second developer runs `git clone`, `minifactory init`, then `minifactory sync`, after another hand or a broken tool pushed a tampered entity ref, a half-written mission creation or an unrestorable content commit to the authority.
- **Expected:** when the fetch in `init` returns flagged refs, `init` reports each of the three kinds: tampered, board and content. The report holds:
  - In the plain form, the same lines `sync` prints for each kind (`tampered <ref> <reason>; minifactory log <id> shows its history`, `board <id> does not read back yet: …`, `content <ref> cannot be restored: …; it is kept as fetched, and minifactory list drives reports it`). They come after the project drive's lines.
  - In the human form, the same warning lines `sync` prints for them (`! tampered …`, `! board …`, `! content …`).
  - In the JSON, the keys `tampered`, `boards` and `contents`, with the shape `sync` gives them (`[{ "reference", "reason" }]`). The three keys are always present: an empty array when there is no authority, when the fetch fails, or when nothing was flagged.

  As with `sync`, these flags do not change the exit code: `init` exits 0 in every case where it exits 0 today.
- **Scope:**
  - `crates/minifactory-cli/src/init.rs`.
  - `crates/minifactory-cli/tests/cli/init.rs`, `crates/minifactory-cli/tests/cli/boundary.rs`, and `crates/minifactory-cli/tests/cli/sync.rs` if a helper is needed from there.
  - `docs/getting-started.md`, in the `init` paragraph and row.

  `crates/minifactory-cli/src/sync.rs` is not in the mission's `touches`. The lines must equal the ones `sync` prints, but they are written in `init.rs`. If the fixer finds this cannot be done without editing `sync.rs`, the fixer stops and says so in `fix-round-1.md`; the human then widens `touches`.

  Suggestion: one function in `init.rs` that maps the three `Fetched` lists to lines, human lines and JSON, worded as `sync.rs` words them.
- **Proof of done:** the tests are written first. Each fails at f9756e5 and passes after the fix. In each, clone b runs `init` for the first time after the authority received the bad ref.
  1. Content. Put `boundary::sync_reports_content_that_cannot_be_restored` back in its original order: b's `init` comes after the bad commit lands on the authority. Its stdout holds the `content refs/minifactory/drive-content/DRV-0002 cannot be restored: … image.png …` line, and `init --json` on a fresh clone gives `contents` with that reference. The test's other assertions stay: the later `sync --json` still has a `contents` array, and `drive restore` still fails naming `image.png` and leaves no folder. This is the only existing test whose expectation moves, from `sync` to `init`. The other two moved tests check `forwarded` (`boundary::sync_carries_a_drive_to_a_second_clone_whose_restore_equals_it`) and that the log is absent before `sync` (`logs::a_clone_that_synced_reads_the_log_of_a_session_run_in_another_clone`). Neither is a flag, so both stay as they are at f9756e5.
  2. Tampered. A new test in `init.rs`. An entity ref on the authority holds a commit whose `state.json` is not what its history replays to, written with the `write_ref` helper of `init.rs` or the authority's git. b's `init` prints the `tampered <ref> …; minifactory log <ID> shows its history` line, and the JSON `tampered` holds the reference.
  3. Board. A new test in `init.rs`, on the pattern of `sync::a_mission_whose_creation_is_in_progress_is_not_called_tampered`: a mission created on a without its milestone, then synced. b's `init` prints the `board MIS-0001 does not read back yet: …` line, and the JSON `boards` holds it.
  4. Nothing flagged. In the existing `init` tests, with an authority and without one, the JSON has `tampered`, `boards` and `contents` as `[]`. `init` prints no `tampered`, `board` or `content` line, and its line counts are unchanged.

  The next reviewer runs:
  - `cargo test -p minifactory-cli --test cli init:: boundary:: sync:: logs::`, and the same set at f9756e5 with the new tests, to see them fail there.
  - `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
  - The new tests as uid 65534 (`setpriv --reuid=65534 --regid=65534 --clear-groups` on a copy).
  - A diff check: `git diff --name-only f9756e5..` lists only files in the scope above and this mission's folder.
- **Non-goals:**
  - `diverged` and `refused` refs, and `junk`. A later `sync` reports them again, so nothing is lost. If `init` printed them too, its output would change for clones in normal states.
  - `fetched <ref>` and `dropped <ref>` lines. They report moves, not flags, and printing them would change `init`'s output for every joining clone.
  - The other notes of `review.md` (NB-0261 to NB-0265).
- **Depends on:** none.
