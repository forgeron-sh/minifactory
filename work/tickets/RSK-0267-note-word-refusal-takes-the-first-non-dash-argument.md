+++
id = "RSK-0267"
type = "RSK"
title = "note_word_refusal takes the first argument that does not start with a dash as the command"
status = "triage"
priority = ""
source = "NB-0267, MIS-0093 review 1, note 2"
closed_by = ""
+++

## What

`note_word_refusal` takes the first argument that does not start with a dash as the command. That holds while `--json` is the only global option and takes no value; a global option with a value would make it read the value as the command.

## Where

- Note: `work/archive/notebook/NB-0267-note-word-refusal-takes-the-first-non-dash-argument.md` (kind `risk`)
- File: crates/minifactory-cli/src/main.rs
- Commit: bd8c654
- Actor: normal use
- Evidence: read only
- Disposition: none
