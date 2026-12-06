+++
id = "DEC-0037"
title = "The binary ships one instruction text per agent role, written for a project that runs on Minifactory, printed by minifactory instructions"
status = "accepted"
amended_by = ["DEC-0115", "DEC-0116"]
kind = "architecture"
+++

## Context

`run` launches the program of `agent.toml` with a prompt the human writes (DEC-0013). Nothing else tells an agent how to work in a project that runs on Minifactory. `agents` writes `AGENTS.md` from the accepted decisions only.

The skills of `.claude/skills/` (DEC-0011) are written for this repository, which does not run on Minifactory (DEC-0001). They read and write `mission.md`, `report.md` and `review.md`, and never tell an agent to call `minifactory milestone`, `review`, `fix`, `question` or `drive`. DEC-0011 left "the installation of the skills ... into the product" to a mission of its own.

The demo rehearsal of 2026-11-28 ran the whole cycle with a stand-in agent (NB-0177). Every step a real agent must take rested on the example prompt of `docs/getting-started.md`. A human who writes a weaker prompt gets agents that do not declare their work, and the demo would prove nothing about the method.

The supervising agent proposed that Minifactory ship its role instructions. The human approved this on 2026-11-28 ("oui je valide").

## Choice

- The binary embeds one instruction text for each agent role: `author`, `coder`, `reviewer` and `fixer`. Each text is the method of that role for a project that runs on Minifactory. Every step that reads or changes the work is a `minifactory` command (`show`, `milestone`, `review`, `fix`, `question`, `drive`, `notebook`), never a file of `work/`.
- The texts follow the method of the skills of DEC-0011, which they adapt: tests first, the four tests of a blocking finding, the fix brief, the limit of rounds. The skills stay the method of this repository. The two sets are kept in line by hand when the method changes.
- `minifactory instructions <role>` prints the text of that role on stdout. It reads nothing and writes nothing, needs no repository, and is a read command (DEC-0035). `human` is not a role it accepts.
- The texts are part of the binary's version. A project gets the instructions of the `minifactory` it runs, with no file to install or keep up to date.
- `run` does not inject the text. The prompt of `agent.toml` points to it: the example of `docs/getting-started.md` becomes one line per role, `Run "minifactory instructions {role}" and follow it for {mission}.` The prompt stays the human's (DEC-0013), and a vendor whose prompt length is limited still works.

## Consequences

- An agent with a shell can work in a Minifactory project from a one-line prompt.
- `agents` still writes `AGENTS.md` from the accepted decisions only. The instructions are not copied into the project, so a session cannot rewrite the method the next session reads (the reason of DEC-0013).
- A change of method touches both `.claude/skills/` and the embedded texts. A test can check that each embedded text names only commands the binary has.
- Implementation is a dedicated mission. NB-0177 is settled by it.
