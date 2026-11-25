# Milestone 2 contract: the `agents` command

| Requirement | Variants | Test (crates/minifactory-cli/tests/cli/agents.rs) |
| --- | --- | --- |
| Reads every decision through the store; writes AGENTS.md at the root of the working tree, whole | file missing; file present with other content; run from a subdirectory | `agents_writes_only_the_accepted_decisions`, `agents_replaces_the_file_whole`, `agents_writes_at_the_root_from_a_subdirectory` |
| One line naming the file and the count | text and `--json` | `agents_writes_only_the_accepted_decisions` |
| Only accepted in the file | one decision of each of the four statuses | `agents_writes_only_the_accepted_decisions` |
| Twice, same bytes | - | `two_runs_leave_the_same_bytes` |
| `--check` exit 0 on a current file | right after a write | `check_passes_right_after_a_write` |
| `--check` exit 1 with one line naming the file | missing; stale after `decision accept` | `check_fails_when_the_file_is_missing`, `check_fails_after_a_decision_is_accepted` |
| `--check` writes nothing | current, missing, stale (state_of before and after) | the three check tests |
| No ref or object written, either form | write form, check form | `no_ref_or_object_is_written` |
| Strays reported, accepted still written | stray ref under refs/minifactory/decisions/ | `a_stray_is_reported_and_the_accepted_still_written` |
| No working tree refused with one line | bare repository, both forms | `a_bare_repository_is_refused` |
| No actor derived | runs under an agent role marker too | `no_actor_is_derived` |
| `--json` {path, decisions, written} and current with --check | write, check current, check stale | in the tests above |

Rulings:
- ruling: `--json` also carries `strays`, as `list` does; why: "reported as list reports them"; if wrong: one field to remove.
- ruling: with `--check` failing, stdout holds the stray lines only (none usually) and stderr the one line; why: one line naming the file; if wrong: small.
- ruling: the path printed is the absolute path of AGENTS.md in the working tree.
