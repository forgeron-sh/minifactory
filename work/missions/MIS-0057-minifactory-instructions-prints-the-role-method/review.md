# Review of MIS-0057, round 1

- Reviewed head: `e2ee9246826e9d1fb35739daa909733a419fa318` (base `97406ac1ca10a78155370f11a66e8c375c8b79ff`), lane light.
- Verdict: **not valid**. One blocking finding.

## Blocking

1. The coder text never says how to read a milestone's body. A coder cannot carry the milestones from the text alone (fix-brief-1.md, item 1.1).

## Method

I read each text as the agent of its role, then ran every command it names on a scratch project outside the repository: a bare authority and a clone, one decision, a one-milestone mission, and the commands run as `author`, `coder`, `reviewer` and `fixer` through `MINIFACTORY_ROLE`. The path run was: `mission new --from`, `decision accept` and `mission ready` (human), `milestone start`, `drive save`, `tests-written`, `implementation-done`, `done`, `drive restore` as reviewer, notebook creation (human), a note written with the template and saved by the reviewer, `notebook --for`, `review not-valid --finding`, `show FIX-0001`, `fix start`, `drive save`, `fix done`, `review valid`.

What matched the texts: every command, subcommand and option the four texts name exists and behaves as written, in the order written. Drive saves at `milestone start/done` and `fix start/done` are boundary saves that only happen when the folder is restored, as the coder text assumes. The reviewer's read-only restore, the notebook note template (`notebook --for` lists it) and `question ask` refusing outside a session all behave as the texts say. `instructions` prints each text; `human`, `robot` and no role are refused; the 7 `instructions` tests pass.

## Where an agent would be stuck or misled

- **Blocks: coder, milestone body.** `show <MIS-ID>` lists milestones as links with their titles; `board` prints titles only. The body of a milestone, which is the spec the contract rows must cover ("each sentence of the milestone", Phase 1), appears only in `minifactory show <MIL-ID>`. The coder text names `show` only for the mission and for `<DEC-ID>`. A coder that follows the text writes contracts from titles.
- Note: reviewer and fixer texts say `minifactory log` gives "the findings of the last verdict". It does not: the verdict line shows the fix identifiers only (`verdict ... agent:reviewer`; JSON `fixes:["FIX-0001"]`). The findings are in `minifactory show <FIX-ID>`. The fixer text does run `show <FIX-ID>`, so the fixer is not stuck; the reviewer after round 1 is told to use `show <FIX-ID>` too. The mission's own context line says the same wrong thing, so this is a product-text mismatch rather than a coder error.
- Note: reviewer step 5 and the coder gate ("`git diff <base>...HEAD`", "`git diff --stat` against the base") do not say where to find the base. In a mission worktree it is the branch the worktree was cut from; the text could say so.
- Note: `docs/getting-started.md` still shows `--allowedTools=Bash(minifactory *),Bash(git *)` in its example. The coder text expects tests and a build (and `checks` runs project commands through `minifactory`, so it is fine), but an agent with only these tools cannot edit files. The line is outside milestone 4's two passages and was there before.
- Note: the coder and fixer texts forbid `minifactory sync`, but the binary lets the coder run it (it pushed). The rule is a text rule only.

## Checklist and process

Checks: `cargo build` and `cargo test -p minifactory-cli --test cli instructions` pass (7 tests). Tests were committed before code per milestone (log shows test commits first). Files in the diff are the mission's touches (instructions texts, `instructions.rs`, `cli.rs`, `main.rs`, tests, `docs/getting-started.md`, report). The getting-started prompt is the one line of DEC-0037. I did not re-run the whole suite or review the checker's regexes beyond the unit tests, since the question put to me was the method texts.

## What I tried to break

An author plan with the template fields (accepted). A coder question outside a session, and with a malformed `MINIFACTORY_SESSION` (refused with one line). A reviewer saving the mission drive (read-only restore). A fixer writing under `fixes/1/` (saved). A reviewer writing a notebook note in the template shape (listed by `notebook --for`).
