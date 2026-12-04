# MIS-0091 fix brief 1

- **Mission:** MIS-0091. **Reviewed commit:** e2a7104 (review 1). **Round:** 1 of 3.
- **Ruling:** after review 1, the human added `crates/minifactory-model/src/drive.rs` to `touches` (cd6e4ea). Every other `touches` entry is as the mission states. In particular, `crates/minifactory-model/src/drive/tests.rs` is not in `touches`.
- **Items, in working order:** 1.1.
- **Out of scope this round:** everything not listed here is a note in the notebook (review 1, "Notebook candidates"). Do not touch it in this round.
- **Assertions:** keep every existing assertion. The one exception is the last assertion of `a_steward_sessions_drive_is_bound_to_nothing_and_belongs_to_no_mission` in `crates/minifactory-store/tests/store/sessions.rs`. This mission added that test, and that assertion states the defect (the clean is refused). Replace it as item 1.1 says, and keep the test's other assertions.

### Item 1.1: `drive clean` cleans a steward session's drive, as DEC-0052 says

- **Blocks because:** it breaks DEC-0052, which is in the mission's `decided` list. DEC-0052 says: "A steward session's drive (DEC-0051) is cleaned by the human with `drive clean`, as any session drive whose mission is not under way." The mission's accepted risk 4 rests on the same rule: "`drive clean` may clean it while the steward still runs: DEC-0052 leaves the cleaning of that drive to the human."
- **Evidence:** at `e2a7104`, in a scratch repository. `minifactory run --steward`, with a fake agent that exits 7, records SES-0001 (`ended`) and its drive DRV-0002. Then:
  ```
  $ minifactory drive clean DRV-0002
  minifactory: cannot clean DRV-0002: DRV-0002 belongs to a session that does not exist
  rc=1
  ```
  The cause:
  - The store's `bound_of` gives the steward's drive `BoundState::None`.
  - `Drive::may_clean` (`crates/minifactory-model/src/drive.rs`, the `Scope::Session` arm) refuses a session drive that is not `BoundState::Session(..)` with `CleanRefusal::NoSession`.
  - The store test named above asserts this refusal.
- **Actor:** the human runs `minifactory drive clean <DRV-ID>`, or `minifactory drive clean` with no identifier, after `run --steward`. This is normal use, the path DEC-0052 names.
- **Expected:** a human `drive clean` cleans the drive of a steward session. This holds:
  - whatever the state of that session: running, stale, ended or lost (accepted risk 4 allows the clean while it runs);
  - whether the drive is named, or the clean has no identifier and cleans every drive it may.

  Everything else stays as it is:
  - A session-scope drive whose session does not exist is still refused with `NoSession`.
  - A mission session's drive is still refused while its mission is under way.
  - A drive already cleaned is still refused with `Cleaned`.
  - An agent marker on `drive clean` still exits 3.
  - The store still reads the steward's drive as bound to nothing (`bound_of` gives `BoundState::None`), and `session_drives(<MIS-ID>)` still leaves it out. Checklist line 3 and milestone 1 say both, and they must stay true.
- **Scope:** any of these files:
  - `crates/minifactory-model/src/drive.rs`
  - `crates/minifactory-store/src/drive.rs`
  - `crates/minifactory-store/tests/store/sessions.rs`
  - `crates/minifactory-cli/src/drive.rs`
  - `crates/minifactory-cli/tests/cli/steward.rs`

  A model test cannot go in `crates/minifactory-model/src/drive/tests.rs`, which is outside `touches`. If the fix makes that file fail to compile, for example through a new `BoundState` variant matched exhaustively there, stop and say so in `fix-round-1.md`.
- **Suggestion:** this is optional, and the fixer owns the design. With `BoundState::None` kept, `may_clean` can tell a steward's drive by the drive's own data: `Drive::for_session` writes `writers = [Role::Steward]` and a `session`. The store can also tell the steward's drive from a missing session before it calls `may_clean`. A design that keeps `bound_of` at `None` keeps checklist line 3 literally true.
- **Proof of done:** write the tests first. Each must fail at `e2a7104` and pass after the fix.
  - **Store (`tests/store/sessions.rs`).** Create a steward session and its drive with `create_session_with_drive`, with content saved into the drive. `clean_drives(&[drv])` cleans it, with `cleaned` set, in four cases:
    - (a) the session is running;
    - (b) it has ended;
    - (c) it was recorded lost;
    - (d) the clean has no identifier list, if the store has such a call; otherwise the CLI test below covers it.

    These must still pass:
    - (e) a session-scope drive whose session ref does not exist is refused with the `NoSession` text;
    - (f) a mission session's drive whose mission is `running` is still refused;
    - (g) a second clean of the steward's drive is refused as already cleaned.
  - **CLI (`tests/cli/steward.rs`).** After `run --steward` with the fake agent:
    - (h) `minifactory drive clean <DRV-ID>` exits 0 as the human, and `show <DRV-ID> --json` shows it cleaned;
    - (i) in a fresh setup, `minifactory drive clean` with no identifier cleans the steward's drive;
    - (j) `drive clean <DRV-ID>` under `MINIFACTORY_ROLE=steward` still exits 3 and changes no ref (`state_of` equal).
  - **Commands the next reviewer runs:**
    - `cargo test -p minifactory-store --test store sessions::`
    - `cargo test -p minifactory-cli --test cli steward::`
    - `cargo test -p minifactory-model`
    - `cargo test --workspace`
    - `cargo fmt --all --check`
    - `cargo clippy --workspace --all-targets -- -D warnings`
  - **Re-running review 1's reproduction:** `drive clean DRV-0002` after `run --steward` must exit 0.
- **Non-goals:**
  - The wrong cause in the `NoSession` message for a drive whose session truly does not exist. The message wording is outside this item, except that a steward's drive must no longer get it.
  - Showing `project` in the plain `show <SES-ID>` field: review 1, note 1.
  - Cleaning a steward drive automatically, or from `orchestrate`: MIS-0092.
- **Depends on:** none.
