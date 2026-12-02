# Review of MIS-0087

Reviewed head: 6d8e614 (code at 4599aa5). Lane `full`.

**Verdict: valid.**

Blocking findings: none. Chores: none.

## Commands

- `cargo fmt --check`: clean.
- `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace`: all pass. Model 676, cli unit 519, cli integration 846 (1 ignored, already ignored), store 385, doctests 1 and 2.
- Tests at 0dd53a9 (stubs), in a separate worktree with its own target directory: `cargo test -p minifactory-model --lib` gives 562 passed, 114 failed. This matches the report. The tests that pass there are the byte-for-byte serialization guards and the "expects none" tests.
- `git diff --stat 56d7ac1 6d8e614`: 14 code files, all in `touches`, plus the mission folder.

## Checklist

| Line | Covering tests | Seen |
| --- | --- | --- |
| parse accepts | `rule/tests.rs`: the example rules, comments and empty, every optional key | read, pass |
| parse refuses | `refuses!` per input, asserting rule (name or position) and key | read, pass |
| stored before reads back byte for byte | E, A, Q fixed JSON strings | pass |
| NoteFacts per type | `the_facts_of_*` | pass |
| each filter alone | one test per filter | pass |
| `missions_since` | after T, at T, running or abandoned | pass; code compares `done > written_at` strictly and counts only missions with a done time |
| `at_least` | three give one in id order, two none | pass |
| acting once | one test per state and kind | pass; `taken` is an exhaustive match on `MissionState` |
| group by file | five grouping tests | pass |
| body | three body tests | pass |
| builders | A, Q, R | pass |
| no I/O, `toml` only | read of `rule.rs`, `rule/parse.rs`, `rule/facts.rs`, `rule/evaluate.rs`; grep finds no `std::fs`, `std::env`, `std::io`, `std::process`, `std::net` | yes |
| preserved behaviour | the one changed literal in the tests (`NOT-0006` to `NTE-0006`) is setup, not an assertion | yes |
| report maps lines to tests | yes | yes |

## Review focus, attacked

- **No I/O.** `parse` takes a `&str`; the only dependency added is `toml`, with a comment saying why. `Cargo.lock` gains only `"toml"` on the model; it was already in the workspace. Its transitive crates (serde_spanned, toml_datetime, toml_parser, toml_writer, winnow) were already in the lock and are MIT or Apache-2.0.
- **One cause per refusal.** The first fault returns. Scratch crate outside the repository, calling `rule::parse`:
  - `[rule]` as a table: refused as `NotToml`, with the cause "rule must be a list of [[rule]] tables".
  - `at_least = 1.5`: "rule a: at_least is not an integer".
  - `at_least = 99999999999`: refused, one cause.
  - a name with an uppercase letter and empty `types`: reported once, as "rule 1: name ...".
  - duplicate name: "rule 2: name "a" is used twice".
  - repeated `status` values: accepted. Harmless.
- **Once per set.** `taken` checks open missions (exhaustive over the states) and open alerts and questions of the same rule that link the note. Another rule's entities and closed ones do not count. The tests cover each case.
- **Mission-proposing rules select only debts and defects.** `read_action` refuses `propose` unless every type is `debt` or `defect`. `Proposal::mission` and `Proposal::milestone` refuse a proposal of another action.
- **Age.** Strictly after the note's time, over missions with a done time only.
- **Grouping.** A group below the threshold uses no note, and a note goes to the first path in byte order whose group reaches the threshold. This is ruling 7 of the report; the mission is silent on it, and it fits "counted in one group only".

## Process

- Stubs and tests first at 0dd53a9, one tests commit for three milestones. Each later commit compiles (the final tree builds and tests pass). I did not build each intermediate commit alone.
- No existing assertion weakened.

## Notebook candidates

Notebook candidate 1:

```
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0087 review 1, note 1"
file = "crates/minifactory-model/src/rule/parse.rs"
commit = "6d8e614"
kind = "design"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

A file with `[rule]` (a table) instead of `[[rule]]` is refused as `NotToml`: "the rules are not valid TOML: rule must be a list of [[rule]] tables". The text is valid TOML, so the error kind and message mislead a little. It is still one cause and names the key.

A later mission could add a `RuleError` variant for it, a few lines.
```

Notebook candidate 2:

```
+++
id = "NB-NNNN"
status = "open"
source = "MIS-0087 review 1, note 2"
file = "crates/minifactory-model/src/rule.rs"
commit = "6d8e614"
kind = "risk"
actor = "crafted"
evidence = "read only"
disposition = "none"
+++

`Rule` and `Action` have public fields, so a caller that builds a `Rule` by hand with `Action::Propose` over other types than debts and defects bypasses the check of `parse`. Only code written to defeat the parser can do it; `parse` is the one path from a file.

A later mission could make the fields private or re-check in `evaluate`, small.
```

## Notebook upkeep

No open note on a file this mission touched was proposed for `fixed` or `obsolete`: I did not find any in the mission's notes.
