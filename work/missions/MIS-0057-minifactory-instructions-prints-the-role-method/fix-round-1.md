# Fix round 1 for MIS-0057

Reviewed commit `e2ee9246826e9d1fb35739daa909733a419fa318`. Fix brief: `fix-brief-1.md`, item 1.1, plus three supervisor additions.

## Item 1.1: the coder reads each milestone's body with `show`

- **Wrong:** `coder.md` named `show` only for the mission and its decisions; `board` prints milestone titles only, so a coder wrote contracts from titles.
- **Changed:** `coder.md` Phase 0 step 2 tells the coder to run `minifactory show <MIL-ID>` for each milestone `board` lists and read its body; the Resuming step (Phase 0 step 5) does the same for the milestone being resumed. `fixer.md` is unchanged on this point.
- **Test:** `instructions::tests::each_text_names_the_commands_of_its_role` gains `minifactory show <MIL-ID>` for the coder. At `8ca313d` (tests commit) it fails with `coder lacks "minifactory show <MIL-ID>"`; it passes after the text change.
- **Siblings checked:** the fixer reads milestones only through the fix items (unchanged); the reviewer reads `show <MIS-ID>`, whose milestone list is links, and the coder's contracts in the drive: it does not need the bodies to judge, and the brief names the coder only.
- **Side effects:** the checker of command names still passes on the four texts (`the_embedded_texts_name_only_commands_of_the_binary`).

## Supervisor additions (not from the brief)

- **(a) `log` and fix identifiers.** `reviewer.md` and `fixer.md` said `log` gives the findings of the last verdict. Both now say the verdict lists the fix identifiers and `minifactory show <FIX-ID>` gives each finding. Test: `minifactory show <FIX-ID>` is a required string of the reviewer and fixer (already present in both texts, so no failing test: it guards the sentence only by reading).
- **(b) The base of the diff.** Checked in `crates/minifactory-store/src/worktree.rs`: a mission's branch `minifactory/<MIS-ID>` is created from the branch checked out in the main working tree (`rev-parse --symbolic-full-name HEAD`). `coder.md` (self-review gate) and `reviewer.md` (step 5) now say the base is the first line of `git worktree list` and the branch is `minifactory/<MIS-ID>`. Test: `git worktree list` is a required string of the coder and the reviewer; the coder one failed at `8ca313d`. The reviewer one was run only through the same test, after the coder line failed first: not shown failing separately.
- **(c) `--allowedTools` in `docs/getting-started.md`.** The example now allows `Bash(minifactory *)`, `Bash(git *)`, `Bash(cargo *)`, `Edit` and `Write`; the bullet says to replace the `cargo` entry with the project's own build and test commands. Assumptions for the human: `claude --help` (2.1.332) shows `Edit` in its example, but not `Write`, so that `Write` is accepted is unverified; that this list is enough for a given project is unverified; no real `claude` session was run.

## Commands on the final commit

`cargo fmt --check` clean; `cargo clippy --workspace --all-targets -- -D warnings` clean; `cargo test --workspace`: 323, 445 (1 ignored), 278, 263, 1, 2 passed, 0 failed.

## Commits since the reviewed head

`8ca313d` (tests), then the text, documentation and report commit that follows it in `git log`.

## Not done

Note kept out of the round: the coder and fixer texts forbid `minifactory sync`, but the binary lets them run it (a text rule only, per the review).

## Notebook candidates

None new.
