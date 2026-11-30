status: closed
ruling: `--where` is replaced by `--state` and `--mission` (no alias); why: DEC-0040 says list takes these two, finer filters are the reader's jq; if wrong: keep `--where` as a hidden alias
ruling: --mission works for milestones, fixes, sessions and questions (types with a mission field); refused with a fix line for missions, decisions and drives
ruling: `list --json` prints one object per entity per line; strays, orphans and missions without a drive are said on stderr, as in the text form; why: results on stdout, the rest on stderr (DEC-0040 practice)
M6, M7: closed; see report.md
