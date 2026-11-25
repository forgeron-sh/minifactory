+++
id = "DEC-0018"
title = "Each drive has its own size cap: 10 MB and 1,000 files by default, 50 MB and 10,000 files for the notebook, raisable by the human"
status = "accepted"
kind = "architecture"
+++

## Context

DEC-0004 caps the size of a drive but leaves the number open, and the direction lists it as an open question. The store applies one fixed cap to every drive today, 2 MB and 200 files, which the notebook (one file per finding, DEC-0005) will exceed soon. On 2026-11-25 the human set the caps: about 10 MB for a drive, up to 50 MB for the notebook, with a limit that can be raised. The file counts are the orchestrator's proposal, sized to the notebook's one file per note.

## Choice

- A drive records its own caps, in bytes and in files, written when it is created.
- Defaults: 10 MB (10,485,760 bytes) and 1,000 files. The drive named `notebook` gets 50 MB (52,428,800 bytes) and 10,000 files.
- The human raises (or lowers) a drive's caps with a CLI command, a human gate (DEC-0010). An agent session never changes them.
- A drive created before its caps were recorded reads with the defaults of its name.
- A save beyond the drive's caps is refused, as today, naming the cap and the command that raises it.

## Consequences

- The notebook can hold years of findings without a special mechanism (DEC-0005 still holds: it is a drive like the others, with larger caps).
- Raising a cap is a visible, logged decision of the human, not a silent default.
- The direction's open question on drive size is settled; sequencing two missions that write one shared drive stays open.
