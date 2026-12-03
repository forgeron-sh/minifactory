# MIS-0122 fix brief 1

- **Mission:** MIS-0122
- **Reviewed commit:** `a60e4c8`. The code is the code of `d9bedb4`.
- **Round:** 1 of 3.
- **Touches widened:** at `a2a1fcd`, the orchestrator, acting for the human, added `crates/minifactory-cli/src/overview/screen.rs` to the mission's `touches`.
- **Items in working order:** 1.1, then 1.2. Neither depends on the other.
- **Everything else** is a note in the notebook (`review.md`, "Notebook candidates") and is not to be touched in this round.
- **Keep every existing assertion.**

### Item 1.1: Fill the Project page of a project opened from `view --all`

- **Blocks because:** the mission's Scope says: "A project opened from the selector or from `view --all` without a project drive opens as before, and its Project page shows the drive missing."
- **Evidence:** at `a60e4c8`, I drove the binary in a pty (`view --all`, Enter, `0`), once on a git repository without `init` and once on the same repository after `minifactory init`. Both runs show `Nothing here yet.` and no section:
  ```
  all 'Nothing here yet' True
  all 'Project drive' False
  all 'Configuration' False
  ```
  `minifactory view` and `0` on the same repository shows the sections.
  - Cause: `Opened::read` (`overview/screen.rs`) reads the snapshot through `view::model::read`, which leaves `project: None`. Only `Live` fills it.
- **Actor:** a human runs `minifactory view --all`, opens a project with Enter and presses `0`. This is normal use.
- **Expected:** a project opened from `view --all` shows its own Project page and warning line, read from that project's store with the `agent.toml` that `run` reads. This holds both for a repository without `init` (the drive, `rules.toml` and the exclusion are missing with `→ minifactory init`, and the authority is missing) and for a repository after `init`. Like the selector's project, it is the same page `minifactory view` shows for that repository.
- **Scope:**
  - `crates/minifactory-cli/src/overview/screen.rs`.
  - `crates/minifactory-cli/src/view/**` if the read needs a shared helper.
  - Leave `view::model::read` filling nothing: `status` and the overview list call it for every project.
  - *Suggestion:* set `snapshot.project` in `Opened::read`, with the agent path from `overview::projects::path_of(run::CONFIG)`.
- **Proof of done:** write these tests first. Each fails at `a60e4c8` and passes after. Put them in `touches`: a `#[cfg(test)]` module in `overview/screen.rs`, or a test file under `view/` that drives `overview::screen::overview_loop`. `overview/screen_tests.rs` is not in `touches`. Use a `TestBackend` with scripted keys, or a pty, on a `projects.toml` in a temporary configuration directory:
  1. `view --all`, Enter on a git repository without `init`, then `0`. The screen shows `Configuration`, `Authority`, `Agent` and `Rules`, and `Project drive` with `→ minifactory init`.
  2. The same after `minifactory init` with an authority and no write since `sync`. The screen shows the drive's id and `0 unsent`.
  3. A project of case 1 shows the warning line `! no authority` on row 4 of the sidebar.

  The next reviewer will run:
  - `cargo test -p minifactory-cli --bin minifactory -- --test-threads 2 <the new tests' filter>`
  - `cargo test -p minifactory-cli --bin minifactory -- --test-threads 2 overview`
  - the pty check of the review again.
- **Non-goals:**
  - `status` gets no Project facts.
  - The overview's list of projects gets no Project facts.

### Item 1.2: Stop silently swallowing a failed tracking-ref write

- **Blocks because:** CLAUDE.md says "No unwrap, panic, `let _ =` on a fallible result". `record_sent` and `record_deleted` (`crates/minifactory-store/src/transport.rs`, lines 390 and 408 at `a60e4c8`) discard the result of `transact` and `delete_refs` with `match … { Ok(()) | Err(_) => {} }`. That is the forbidden discard in another form, and the site carries no comment. The reason is only in the doc comment above.
- **Evidence:** at `a60e4c8`, `grep -n "Ok(()) | Err(_) => {}" crates/minifactory-store/src/transport.rs` shows:
  ```
  390:            Ok(()) | Err(_) => {}
  408:            Ok(()) | Err(_) => {}
  ```
- **Actor:** any successful push whose tracking-ref write then fails. Examples: a ref lock held by another writer, or a concurrent fetch that moved the tracking ref.
- **Expected:** either form is accepted. The next review judges whichever is chosen.
  - **(a) A warning.** The failure reaches the caller as a warning, and the push stays a success.
  - **(b) A rule exception.** At each of the two sites, a comment says why discarding the failure is right there: the push already landed, and a missed record only reads as unsent until the next fetch or push. The exception is documented once, under CLAUDE.md's rule on exceptions.

  In both forms, the outputs of `sync`, `push` and `run` stay byte for byte unchanged.
- **Scope:** `crates/minifactory-store/src/transport.rs`. With (a), also the callers inside `touches` that receive the warning.
- **Proof of done:**
  - **For (a):** a store test in `tests/store/sync.rs` makes the tracking-ref write fail. For example, it holds a `.lock` file on the tracking ref. It asserts that the push succeeds and that the warning names the ref. The test fails at `a60e4c8`.
  - **For (b):** the comments at both sites. Nothing else at those sites changes.
  - **In both cases:** `tests/cli/sync.rs` and `tests/store/sync.rs` pass unmodified. Run:
    - `cargo test -p minifactory-store --test store -- --test-threads 2 sync::`
    - `cargo clippy -p minifactory-store --all-targets -- -D warnings`
- **Non-goals:** the accepted risk that a concurrent fetch leaves a tracking ref one write behind (the mission's "Accepted risks").
