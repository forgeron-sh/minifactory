# Contract, MIS-0114

Rows: requirement (short), variants, test (file), guards a fix (fails on old code: yes for every row, all change behaviour).

## M1 malformed identifier
- shown::parse / parse_any usage error. Variants: show, log, logs, diff, worktree, run with `nonsense`; show and run with `MIS-9`; `list sessions --mission nonsense`. Test: exit_codes.rs `a_malformed_identifier_exits_2_and_a_missing_one_exits_1`.
- Well-formed missing still exit 1: `show MIS-0042`, `list sessions --mission MIS-0042` (names MIS-0042, stdout empty). Same test.
- Missing argument names itself: `run` alone names `<MIS-ID>`; `show` alone names an argument. exit_codes.rs `a_missing_argument_names_itself`.
- Existing tests changed: read.rs (loop split, `--mission MIS-1`), diff.rs, create.rs, initiatives.rs, questions.rs (answer QST-1, list --mission MIS-1).
- Reading: `list <kind> --mission` checks the mission exists for every kind that links to one (milestones, fixes, sessions, questions).

## M2 dry run of merged
- `run --dry-run MIS-0001` done+merged: `already-merged MIS-0001`, JSON {mission, phase:null, already_merged:true}, exit 0. Variants: plain, JSON; done not merged prints as before. run.rs.
- docs rows: git diff.

## M3 tests-written
- untracked file refused; committed-then-modified refused; empty directory refused; committed unchanged records hash. coder.rs. Instructions 2.2.1 + changelog + instructions.rs test.
- Callers that declare tests with no commit now commit first.

## M4 --launch by hand
- Refused exit 3 naming `minifactory run MIS --step`: variable missing / wrong pid; coder and reviewer; with and without --dry-run; nothing written. run and orchestrate still launch (existing tests); agent env holds no variable (new fake-agent dump). Hints: mismatch -> `--step`, `{lane}` -> no command.
- Helper in common.rs for hand launches.
- Reading: refusal precedes everything (before store read); variable must equal parent pid (std::os::unix getppid: use `std::os::unix::process::parent_id()`).
