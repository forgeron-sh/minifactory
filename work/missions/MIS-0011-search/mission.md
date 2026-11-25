+++
id = "MIS-0011"
title = "CLI: search the titles and bodies of the entities"
status = "ready"
lane = "light"
difficulty = "medium"
model = "opus"
decided = ["DEC-0006", "DEC-0009"]
context = ["CLAUDE.md", "work/missions/MIS-0006-cli-read/mission.md", "crates/minifactory-cli/src/read.rs", "crates/minifactory-cli/src/shown.rs", "crates/minifactory-cli/tests/cli/read.rs"]
touches = ["crates/minifactory-cli/src/search.rs", "crates/minifactory-cli/src/cli.rs", "crates/minifactory-cli/src/main.rs", "crates/minifactory-cli/tests/cli/search.rs", "crates/minifactory-cli/tests/cli/main.rs", "crates/minifactory-cli/tests/cli/common.rs"]
drives = []
+++

## Objective

Entities live in git refs (DEC-0006, DEC-0009), so GitHub cannot search them, and the CLI has `list`, `show`, `log` and `board` (MIS-0006) but no way to find an entity by its text. After this mission, `minifactory search <TEXT> [--type <TYPE>]` prints every entity whose title or body contains TEXT, ignoring case, with each matching line, as text and as one `--json` value. It reads only, like the other read commands. A human or an agent observes it by running the command in a repository whose refs hold entities.

## Scope

**Out of scope.**
- Regular expressions, word boundaries, several terms combined: a literal substring is what the direction asks of the CLI for now; a later mission adds more if use shows the need.
- Searching the event history (`log`), refusal texts or any field other than the title and the body (the name for a drive): the snapshot is what a reader sees with `show`.
- Searching the files inside drives: drives are real folders, read with `grep -r` once restored (`docs/direction.fr.md`).
- Searching `work/` of this repository: it is not in the store (DEC-0001).
- `--where state=<state>` on `search`, and any change to `list`, `show`, `log` or `board`.
- `minifactory diff`: a mission of its own.

**Accepted risks.**
- Case folding is Rust's `str::to_lowercase` on both sides: a few letters whose lower case depends on the language (Turkish dotted I) may not match as a speaker expects. Accepted: titles and bodies are English (CLAUDE.md).
- The search reads every entity of the searched kinds on each call, with no index: accepted, repositories hold hundreds of entities, not millions.

**Review focus.**
- A kind left out of the search, or searched on the wrong field (a drive has a name and no body): milestone 2, one matching and one non-matching entity per kind.
- Case folding on non-ASCII letters, and line numbers in a body of several lines: milestone 1.
- A stray ref or an unreadable entity that stops the search instead of being reported: milestone 2.

## Milestones

1. **Matching a query against a text, tests first.** A module `crates/minifactory-cli/src/search.rs` holds a pure function that takes a query and the text of one field and returns the hits: for each line of the text that contains the query, ignoring case on both sides with `str::to_lowercase`, its line number starting at 1 and the line as written, unchanged. A title is a text of one line. A body with two matching lines gives two hits, in line order; a text with no match gives none. The query is checked before any read: empty, only whitespace, or holding a line break (`\n` or `\r`) is refused with the one-line error of `crate::failure::Failure` (exists, reuse) naming the query and the reason. Unit tests in the module, written before the function and failing before it: ASCII case ("Store" finds "store" and "STORE"), non-ASCII case ("étape" finds "ÉTAPE"), a match in the middle of a line, two lines of one body, the first and the last line of a body, no match, and each of the three refused queries. Leaves the command to milestone 2.

2. **The `search` command, end to end.** `minifactory search <TEXT> [--type <TYPE>]`, where TYPE takes the values of `list` (`missions`, `milestones`, `fixes`, `decisions`, `drives`; the `Kind` enum in `cli.rs` exists, reuse). Without `--type` it searches the five kinds in that order; inside a kind, in identifier order. It searches the title and the body of missions, milestones, fixes and decisions, and the name of drives, through the `Shown` trait in `shown.rs` (exists, reuse); field names in the output are `title`, `body` and `name`. Text output: for each matching entity, the line `Row::line` prints today, then one line per hit, indented by two spaces, `<field>:<line>: <text>`. No match prints `no match for "<TEXT>"` and exits 0. A stray ref or an entity the store cannot read is reported as `stray <reference>: <reason>`, as `list` does, and the other entities are still searched. `--json` prints one value: `query`, `type` (the plural, or null), `matches` (each with `id`, `kind`, `title`, `state`, and `hits`, each with `field`, `line`, `text`) and `strays` (each with `reference` and `reason`). End-to-end tests in `crates/minifactory-cli/tests/cli/search.rs`, through the compiled binary, written before the command: each kind has one entity that matches (in its title, or in its body on its second line) and one that does not; `--type` keeps one kind only; text and JSON carry the same data; no match; a refused query exits 1 with one line on stderr; a stray ref under `refs/minifactory/missions/` is reported and the other missions are still found; the repository is unchanged after a search. Test helpers that exist only in `tests/cli/read.rs` are copied into `search.rs`, not moved (see Notes).

## Checklist

- [ ] `minifactory search <TEXT>` prints each entity of the five kinds (mission, milestone, fix, decision, drive) whose title (name for a drive) or body contains TEXT, and no entity that does not, shown by an end-to-end test with one matching and one non-matching entity per kind, the body match on the body's second line.
- [ ] Matching ignores case for ASCII and non-ASCII letters: "Store" finds "store" and "STORE", "étape" finds "ÉTAPE", shown by unit tests in `search.rs` that fail before the function exists.
- [ ] Each hit gives its field (`title`, `body` or `name`), its line number starting at 1 and the line as written; a body with two matching lines gives two hits in line order, shown by a unit test and by the end-to-end test.
- [ ] `--type <TYPE>` searches only that kind, for each of the five values, shown by an end-to-end test where the same text matches entities of several kinds; an unknown TYPE is a usage error with exit code 1.
- [ ] With no match, `search` prints `no match for "<TEXT>"`, exits 0, and its JSON has an empty `matches`, shown by an end-to-end test.
- [ ] Refused query: an empty query, a query of only whitespace, and a query holding a line break each exit 1 with one line on stderr naming the reason, shown by unit tests and one end-to-end test per case.
- [ ] Text and `--json` carry the same data: every `id`, `field`, `line` and `text` of the JSON appears in the text output, and the JSON parses, shown by an end-to-end test.
- [ ] A stray ref under `refs/minifactory/missions/` is reported in the text and in `strays` of the JSON, and the readable missions are still searched, shown by an end-to-end test.
- [ ] `search` writes no ref, no object and nothing in the working tree, shown by comparing `state_of` before and after in an end-to-end test.
- [ ] Preserved behaviour: the existing tests of `list`, `show`, `log` and `board` pass with their assertions unchanged.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

Context: `MIS-0006` is the mission that built the read commands; `read.rs` and `shown.rs` are the patterns to follow (`listed`, `Row`, `Shown`, the stray handling and `Output`), and `tests/cli/read.rs` shows how a seeded repository and the text/JSON comparison are written. The CLI is a thin layer: every ref access goes through `minifactory_store::Store`, never git directly.

Choices made by the author:
- A literal substring, not a regex: no new dependency, and the direction only asks the CLI to be searchable.
- Exit 0 on no match, unlike `grep`: the read commands all exit 0 on an empty result (`list` prints "no missions").
- Case folding with `to_lowercase` and not a Unicode case-folding crate: no dependency; the risk is accepted in Scope.
- The matching function lives in the CLI and not in `minifactory-model`: it is presentation of text, not a rule of the work.
- A query holding a line break is refused, since matching is per line and such a query could never match.

No new dependency is needed. If one seems needed, stop and say so in the report.

`tests/cli/read.rs` is outside `touches`: copy the few helper lines you need from it into `tests/cli/search.rs`; a new helper both could use goes to `tests/cli/common.rs`.

Notebook notes: none applies. NB-0031 (show of a decision lists no reverse links) is open and is not settled here.
