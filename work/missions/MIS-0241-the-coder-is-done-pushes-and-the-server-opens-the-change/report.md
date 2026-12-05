# MIS-0241 report

Complete for the coder's side. The last `minifactory milestone done` now pushes the mission branch (`minifactory/MIS-NNNN`, DEC-0022) to `origin` before it writes the step that requests the review. When the push fails nothing is written and the cause is printed on one line. A repository with no remote has nothing to push to and goes on as before. The server already opens the change of a mission in review (MIS-0155), so no protocol change was needed.

## Differences from the mission text

The mission names `claude/mis-NNNN-...` as the branch; DEC-0022 and `mission_branch` give `minifactory/MIS-NNNN`, which is what the server opens the change for, so that is what is pushed. The mission's first checklist line asked for `checks` on an in-process server with GitHub recorded; the CLI test stops at `review` and MIS-0155's `a_done_coder_gets_one_labelled_change_and_the_mission_moves_to_checks` covers review to checks. Merge rounds and `minifactory checks` in the coder instructions are left to MIS-0158.

## Checklist

| Line | Proof |
| --- | --- |
| Push, mission in review | `tests/cli/coder_push.rs`: `the_last_done_pushes_the_mission_branch_before_it_requests_the_review`, plus `a_milestone_that_is_not_the_last_pushes_nothing` |
| Refused push writes nothing | `a_remote_that_refuses_the_push_writes_no_step_and_says_why_in_one_line` (pre-receive hook; mission stays running, milestone stays implementation_done) |
| No remote | `a_repository_with_no_remote_has_nothing_to_push_and_the_review_is_requested` |
| Instructions | `tests/cli/instructions.rs`: `the_coder_ends_with_the_push_of_its_last_done_and_merges_nothing` |
| Gates | `cargo test -p minifactory-cli --test cli`: 596 passed. The bin tests pass except `every_builtin_view_answers_on_an_empty_warehouse`, which needs `duckdb` on PATH. Clippy and the workspace suite are left to CI. |

## Review

One fresh pass. Kept on purpose: the skip when there is no `origin` (a local-only project and the existing CLI tests have no remote; with an `origin` a failed push stops the step), and the mission file edits (the coordinator asked for the refresh and `ready`). Fixed: the check is now for `origin` itself.

## Not done

The runner that launches the session (MIS-0170) does not exist, so nothing sets up the session's git credentials; the push uses the machine's.
