# Contract MIS-0062

Rulings (cost if wrong in brackets):
- R1 `--json` > `MINIFACTORY_FORM` > detection (tty and no role = human). [test hook never beats --json: low]
- R2 JSON failure: stdout keeps `{"error":{"what","why","fix"}}` as today (only-adds rule); stderr also gets flat `{"error":what,"why":why,"fix":fix}`. [scripts reading stdout keep working]
- R3 Malformed role marker is a refusal (3). No "agent command without its role" refusal exists: the human may take any step (DEC-0010), so that variant is unreachable and not built.
- R4 Colour: human form only; off for non-empty NO_COLOR or TERM=dumb. 16 ANSI colours (SGR 30-37/2/1).

## M1 reader
- one function chooses the form: json/plain(non-tty)/plain(role set)/human; hook values human|plain|json; colour off for NO_COLOR non-empty, TERM=dumb, not human. Tests: unit `output::tests`.
## M2 exit codes
- 0 done / 1 failed / 2 usage / 3 refused (require_human, require_role, fits, bad marker) / 124 timeout. Tests: tests/cli/exit_codes.rs, one per code + each refusal path kind.
## M3 errors
- human stderr `✗ what`, reason indented 2, `  → fix`; plain one line; JSON stderr; warnings `! text` / `warning: text` / JSON-less. Tests: tests/cli/errors.rs per form (usage error, store failure, warning).
## M4 plain per command: keyword lines; docs section. Tests per command in existing tests (updated expectations) + tests/cli/plain.rs.
## M5 human per one-shot command: status, show (mission, decision, question, session), list, log, logs, notebook, gates. Tests tests/cli/human.rs (NO_COLOR=1) + one colour test.
## M6 run/orchestrate: render function unit tests; plain per-phase lines; agent output hidden in human form.
## M7 docs.
