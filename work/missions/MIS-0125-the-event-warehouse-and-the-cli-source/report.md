# MIS-0125 report

## What was built

Every event now has one envelope, a new crate keeps them on the user's machine, and two commands read and feed it.

- **The envelope** (`minifactory-model/src/event.rs`, `event/`). `Envelope<D>` holds the CloudEvents 1.0 attributes and DEC-0090's extensions; `D` is the payload, so the model needs no JSON type and keeps no I/O. `validate` names the first missing attribute among `specversion`, `id`, `source`, `type` and `time`, checks that `id` is a ULID and that both times are RFC 3339, and refuses a type absent from the registry when the source starts with `minifactory://`. Another producer's type stays its own. ULIDs and times are written by hand (`event/ulid.rs`, `event/time.rs`), which costs about 200 lines and no dependency. The registry holds sixteen types: one `dev.minifactory.<kind>.recorded.v1` per kind of entity and the two alert transitions, each with a schema in `minifactory-model/schemas/` and the keys of its `data` that are content.
- **The warehouse** (`crates/minifactory-events`). `Writer` appends one line per event to `raw/day=<date>/<writer>.jsonl`, where the writer's name holds the host, the process id and random bits, so no two processes share a file and no lock is taken. `Scrubber` masks strings under credential-looking keys, fifteen patterns after gitleaks' rules, and every environment value longer than 8 characters, turns joinable identifiers (`email`, `user_id` and the like) into `hmac:` plus 16 bytes of HMAC-SHA256 under a key kept in the warehouse, and counts every replacement in `scrubbed`. `sources.toml` declares `[source.<name>] kind = "..."` with the nine kinds of DEC-0090; only `cli` has an adapter. `ingest` runs the four steps (parse, scrub, wrap, append) and skips a `source` and `id` already held. The `cli` adapter reads what `minifactory log --json` prints; each event's ULID is built from the commit's time and the first 80 bits of its hash, so a replay adds nothing. `compact` turns each closed day into one zstd Parquet file once DuckDB reads back as many complete rows as the day's files hold lines, and otherwise leaves the JSONL and appends the mismatch to `compaction.log`. `drop_content` rewrites a compacted day older than 90 days without the content keys of its type and without `dataref`, with a new `recordedtime`. Alert rules are read from `rules/alerts/*.toml` and evaluated with a long and a short window, `for`, `keep_firing_for` and `min_count`; their state is kept in `alerts.json` and each transition is a registered event.
- **The commands** (`crates/minifactory-cli/src/events.rs`). `minifactory events query <view | sql>` answers SQL over the view `events`, or a view: `<config>/minifactory/views/<name>.sql` first, then the three built-in views `per_type`, `per_day` and `verdicts`. `minifactory events ingest` runs the declared sources, compacts the closed days, drops old content and evaluates the alert rules. The configuration directory is DEC-0013's (`run::config_location`); the data directory is `$XDG_DATA_HOME/minifactory`, else `$HOME/.local/share/minifactory`, else `%LOCALAPPDATA%\minifactory`, and the warehouse is `events/` under it.
- **CI.** The scope step knows the new crate (model, then events, then cli), runs `cargo test -p minifactory-events` and the new `--test events` binary, and installs the DuckDB command line from DuckDB's own wheel on PyPI before the tests.

## DuckDB, measured first

The bundled `duckdb` crate (1.20001, features `bundled`, `json`, `parquet`, no defaults) was built in this workspace on the session's 4-core machine, with the repository's profile (dependencies at `opt-level = 2`):

- clean build: 17 min 22 s wall, 59 min of CPU; a second clean build of the same library took 16 min 10 s wall, 55 min of CPU;
- the build directory of `libduckdb-sys` took 8.1 GB and `libduckdb.a` 4.3 GB, with debug information on;
- the library was built three times in one evening, once for each set of features cargo resolved (the events crate alone, its tests, then the CLI), each time from scratch;
- the release binary of the CLI is 16.1 MB without DuckDB. Its size with the bundled library was not measured to the end: the cost above already settled the choice.

The cached build was not measured in CI. It did not need to be: CI builds the workspace in several cargo invocations (clippy, then one test step per crate), each of which may resolve its own feature set, and the Windows check cross-compiles the C++ for `x86_64-pc-windows-gnu`, which needs a MinGW C++ toolchain the runner does not install. One rebuild alone is 16 minutes against the 60 seconds the mission allows, so the warehouse uses the fallback the mission names: the `duckdb` binary through a process (`minifactory-events/src/engine.rs`). Each call starts `duckdb -json -bail -init <empty file>` on an in-memory database, feeds the SQL on standard input and parses the JSON it prints; `AI_AGENT` is removed from its environment because DuckDB 2.0 changes its output when an agent sets it. The licence check of the fallback is trivial: no new native dependency. A missing binary is refused with the install page. Locally the tests ran against DuckDB 2.0.1, from the same PyPI wheel CI downloads.

## Decisions where the mission left room

- The `cli` adapter makes one type per kind of entity, `dev.minifactory.<kind>.recorded.v1`, whose `data` is the entry of `log --json` (`entity`, `event`, `head`, `actor`, `record`). One type per event of the model would have meant about sixty schemas that change with every new event of the model; the event's name is `data.event`, which the views filter on.
- The content of a registered type is a list of keys removed at any depth of `data`: for the store's records `body`, `text`, `reason`, `next`, `goal`, `input`, `options`, `cause` and `answer`. A finding keeps its `title` and loses its `body`. Another producer's events lose only `dataref` at the horizon, until their source declares their content.
- A day file is chosen by the time of each write, not the time of the event, read at every append, so a run that crosses midnight moves to the new day. Compaction removes only the raw files it counted, and only if their size has not changed since; a file appended to meanwhile stays and is merged into the next compaction of that day, and the view keeps one row per source and id until then.
- The view `events` keeps one row per `source` and `id`, the one recorded last, so two writers ingesting the same source at the same moment still count once.
- The scrubber also scrubs `subject`. It counts an HMAC as a masked value.
- An alert rule's query returns `grp`, `value` and `n` and holds `{since}` where the window starts. A rule fires when the long window passes the threshold over at least `min_count` events and, if `short_window` is set, the short window passes it too; it resolves once it has not held for `keep_firing_for`. Rules live in `<config>/minifactory/rules/alerts/`, beside `sources.toml` and `views/`.
- The built-in views live in `crates/minifactory-cli/src/events/views/`, inside the mission's touches, and a user's views directory overrides them. The mission says views are kept with the instructions set; moving them to `crates/minifactory-cli/instructions/views/` is one line of `include_str!` each once that set has a place for them.
- The project of a `cli` event is the declared `project`, else the name of the working tree's folder.

## Files outside the touches

- `.github/workflows/ci.yml`: asked for with the mission, to scope and test the new crate and install DuckDB.
- `crates/minifactory-cli/src/help.rs` and `crates/minifactory-cli/tests/cli/help.rs`: a test requires every command to sit in one circle of the help, so `events` joins the Read circle.
- `crates/minifactory-cli/tests/events.rs` is a one-line crate root that loads `tests/events/events.rs` under `cfg(test)`, so clippy's test rules apply to its helpers, as they do for the `cli` binary.

## Checklist

| Line | Proof |
| --- | --- |
| A missing `id`, `source`, `type` or `time`, or an unregistered type from a Minifactory source, is refused with the attribute named | `event::tests::each_missing_required_attribute_is_named`, `an_unregistered_type_from_a_minifactory_source_is_refused`, `a_bad_id_or_time_is_named`: ok |
| Every registered type has a JSON Schema and a `.vN` suffix | `event::tests::every_registered_type_has_a_schema_and_a_version`, `every_entity_kind_has_its_recorded_type`: ok |
| Two processes appending 1,000 events each lose none and corrupt no line | `write::two_processes_append_the_same_day_and_lose_nothing`: ok (runs its own test binary twice as the two writers, parses all 2,000 lines, then counts them with DuckDB) |
| AWS secret, GitHub token, 9-character environment value masked and counted | `scrub::an_aws_secret_in_an_assignment_is_masked`, `a_credential_key_is_masked_and_counted`, `a_github_token_is_masked_wherever_it_is`, `an_environment_value_of_nine_characters_is_masked`; through the binary, `events::an_environment_value_never_reaches_the_warehouse`: ok |
| The same recorded store log ingested twice adds its events once | `ingest::the_same_log_ingested_twice_adds_its_events_once`, `ingest::a_recorded_log_is_written_as_expected` (15 events against `tests/fixtures/store-log.events.jsonl`); through the binary, `events::ingest_then_query_counts_every_commit_of_the_store_once`: ok |
| `events query` with SQL and with a named view; an unknown view names itself and the views directory | `events::ingest_then_query_counts_every_commit_of_the_store_once`, `events::a_named_view_answers_and_an_unknown_one_names_its_directory`: ok |
| A closed day becomes one Parquet file with the same row count; a mismatch stays JSONL and is logged | `compact::a_closed_day_becomes_one_parquet_file_with_the_same_rows`, `compact::a_day_whose_count_differs_stays_as_jsonl_and_is_logged`, `today_is_not_compacted`, `late_lines_of_a_compacted_day_are_merged_into_it`: ok |
| Past the horizon a day keeps envelope, numbers and categories and drops content | `compact::past_the_horizon_a_day_keeps_its_envelope_numbers_and_categories_and_drops_content`: ok |
| An alert fires after `for`, not under `min_count`, resolves after `keep_firing_for`, each transition an event | `alert::a_rule_fires_after_for_and_not_before`, `a_rule_does_not_fire_under_min_count`, `a_rule_resolves_after_keep_firing_for`, `the_short_window_resets_fast`, `each_transition_is_an_event_of_the_warehouse`: ok |
| Repository checks, `cargo deny`, code rules | `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo check --workspace --target x86_64-pc-windows-gnu` with `-D warnings`: clean. The new `deny.toml` allows only the permissive licences the tree holds; `cargo deny check licenses bans sources` (cargo-deny 0.21.0): `bans ok, licenses ok, sources ok`. CI does not run it yet |

Test runs: `cargo test -p minifactory-model --lib event::` 11 passed; `cargo test -p minifactory-events` 32 passed; `cargo test -p minifactory-cli --test events` 4 passed; `cargo test -p minifactory-cli --bins` 855 passed after the merge of main; `cargo test -p minifactory-cli --test cli help` 20 passed. The whole `--test cli` binary was left to CI.

## New dependencies

- `regex`: the scrubber's patterns, in linear time, so a long payload cannot stall ingest.
- `hmac` and `sha2`: the HMAC of joinable identifiers. They bring RustCrypto's own crates `digest`, `block-buffer`, `crypto-common`, `hybrid-array`, `typenum`, `const-oid`, `cmov`, `ctutils` and `cpufeatures`.
- `regex` brings `regex-syntax` and `aho-corasick`, its parser and its literal search.
- `getrandom` (already in the tree): the random bits of ULIDs, of a writer's name and of the HMAC key.
- No ULID, zstd or Parquet crate: ULIDs are 60 lines in the model, and DuckDB writes zstd Parquet itself.
- The gitleaks rules are copied as fifteen patterns in `scrub.rs`, with their source named; gitleaks is MIT.

## Not done

- The `checks`, `claude-code`, `transcript`, `git`, `report` and outside sources: their kinds parse and are skipped with a warning.
- Nothing runs `events ingest` on a schedule; "nightly" compaction happens at the first ingest after a day closes.
- The scrubber's rules are a subset of gitleaks' (the common tokens and the generic assignment); the accepted risk of the mission covers the rest.

## Fix round

The review found four things to fix, all fixed with tests where a test can show them:

- A run of `ingest` that crossed midnight could append to a day another run was compacting, whose raw folder was then removed whole. The clock is now read at each append, and compaction removes only the files it counted whose size has not changed.
- Compaction removed the old Parquet file before renaming the new one into place. The rename now replaces it in one step.
- The alert state was written before the transition events were appended, so a failed append lost the transition for good. `alert::evaluate` now appends the events first and writes the state last (`each_transition_is_an_event_of_the_warehouse` checks the event is in the warehouse).
- `project` and `role` were not scrubbed, so a folder named after an environment value reached the file. They are now (`ingest::a_project_named_after_an_environment_value_is_masked`).
- The `cargo deny` line of the checklist is now proven by a `deny.toml` and a run of cargo-deny.

The review also asked for the human to accept that every user now needs `duckdb` on `PATH`: that is the cost of the mission's fallback, and the reason it is named in the pull request.
