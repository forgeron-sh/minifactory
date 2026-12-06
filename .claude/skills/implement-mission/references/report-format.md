# Report format

`report.md` in the mission folder, in prose and tables. As long as the evidence needs. Do not restate the mission and do not tell the story of the session.

1. **Status line.** `Complete: N of N checklist lines covered; format, lint and tests pass on <commit>.` or `Blocked: <line>; question: <one sentence>.`
2. **What was built.** Per milestone, two to four sentences naming modules and public items.
3. **Checklist, line by line.** A table: line (verbatim, shortened if long) | tests (file and name) | variants covered | evidence (fails on old code, passes N runs, count).
4. **Commands on the final commit.** Command, result, counts.
5. **Tests run against the code before the change**, when required. Tests commit, new tests that fail there, new tests that pass there and why that is expected.
6. **Commits that changed tests.** Per test: setup only or assertion, and why no assertion was weakened.
7. **Tests removed.** One line per removed test, naming it and giving the reason; "None." when there is none. `minifactory check mission` reads this section by its heading.
8. **Dependencies.** One line per package `Cargo.lock` gains, named as it is there, with its reason and its licence; "None." when there is none. `minifactory check mission` reads this section by its heading.
9. **Decisions where the mission left room.** Ruling, why, cost if wrong.
10. **Assumptions that turned out false.** What the mission or you assumed, and what is true.
11. **Not done, and why.**
12. **Notebook candidates.** Things noticed outside the mission and not fixed, each with a file and a commit.

# Notes format (mission drive)

`milestones/<id>/contract.md`: the contract rows of that milestone.

`milestones/<id>/notes.md`, one fact per line, appended:

```
status: tests committed | code committed | closed
tests commit: <sha>   code commit: <sha>
counts: <n> new tests, <n> pass
ruling: <choice>; why: <reason>; if wrong: <cost>
surprise: <fact>; evidence: <file or command>
next: <the exact next action>
```

Do not copy command output into notes. Point to the file.
