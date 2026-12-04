# MIS-0122 fix round 1

Reviewed head a60e4c8 (code of d9bedb4); brief `fix-brief-1.md`.

## Item 1.1: the Project page of a project opened from `view --all`

**Wrong:** `Opened::read` (`overview/screen.rs`) used `view::model::read`, which leaves `Snapshot.project` empty, so the page said `Nothing here yet.`

**Changed:** `overview_loop` takes the place of `agent.toml` (`projects::path_of(run::CONFIG)`, computed once in `overview::screen`), `Opened` holds it, and `Opened::read` fills `snapshot.project` with `project::read`. `view::model::read` still fills nothing, so `status` and the overview list are untouched. `view::project_tests` and its `Repo` are `pub(crate)` so the overview test uses the same repositories.

**Tests** (`overview/screen_tests.rs`), failing at the tests commit (`Nothing here yet`, no sections, no row 4 line) and passing after: `a_project_opened_from_view_all_without_init_shows_its_page_with_the_commands`, `..._after_init_shows_its_drive_and_no_unsent`, `..._without_authority_warns_on_row_4_of_the_sidebar`. `cargo test -p minifactory-cli --bin minifactory -- --test-threads 2 overview`: 42 passed.

**Siblings and side effects:** the other `overview_loop` callers (`overview.rs`, two in `screen_tests.rs`) pass the new argument; the 39 existing overview tests pass unmodified. The pty check of the review was not rerun: no terminal here.

## Item 1.2: the discarded tracking-ref write

**Chosen:** form (b). Both sites in `transport.rs` (`record_sent`, `record_deleted`) carry a comment stating the exception: the push has landed, and a missed record only reads as unsent until the next fetch or push. Nothing else changed there; outputs are unchanged. `cargo test -p minifactory-store --test store -- --test-threads 2 sync::`: 59 passed; clippy on the workspace clean.

## Commits since a60e4c8's review head (fd36929)

See `git log fd36929..HEAD`: the tests commit of 1.1, the fix commit of 1.1 and 1.2, and this record.

## Notebook candidates

- `overview_loop` and `Opened` now carry the agent path; `Live` and `Opened` build the Project snapshot the same way and could share one helper.

## Not done

The pty check; the full-run numbers are in `notes/checks.md`.
