# MIS-0112 report

`work/FLOW.md` gained seven bullets in "What the orchestrator does, and no more", one per rule of milestone 1, each tagged with its decision. The three prompts each gained one paragraph holding both rules of milestone 2. No code changed, so no cargo command was run.

## Checklist

- Seven rules in `FLOW.md`: the lines are added after the "Reviews are read..." bullet. Three building agents (DEC-0097 choice 1); no local test after a clean merge and conflicted crates tested (DEC-0093 point 4); one push per merged mission, bookkeeping included (point 4); red CI fixed before the next merge (point 5); long-lived processes ended when an agent reports and after a full CLI suite run (DEC-0097 choice 3); no `nohup`, `setsid` for a detached run (choice 4); worktree and build folder removed after merge (choice 5). Proof: `git diff HEAD~1 -- work/FLOW.md`.
- Prompts: `coder.md`, `fixer.md` and `reviewer.md` each hold "Before you report, end any `minifactory view` or other long-lived process you started, with `kill -9` if it does not end. Never launch a run under `nohup`: its children ignore SIGHUP." Proof: `grep -c nohup work/prompts/*.md` gives 1 for each.
- Preserved behaviour: the `FLOW.md` diff has only added lines. In `coder.md` the sentence "Stay open after the pull request..." is kept and "Everything you write is in English." moves to its own paragraph.
