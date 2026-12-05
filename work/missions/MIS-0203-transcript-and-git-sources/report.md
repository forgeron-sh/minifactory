# MIS-0203 report

The `transcript` and `git` sources of the events warehouse (DEC-0090) are delivered, one milestone.

`git` reads `git log --all` run with `git_source::LOG_ARGS` and writes one event per commit: `git.commit`, `git.merge` (more than one parent) or `git.revert` (a "This reverts commit" body or a `Revert "` subject, with the reverted hash). The id is a ULID from the commit time and hash, so a second run adds nothing.

`transcript` reads Claude Code transcript lines and keeps only the `user` entries that hold the human's own text, so tool results and the assistant are skipped. Fenced blocks, diff lines, indented lines and any paragraph of 6 or more lines are removed as pasted material, and a line ending with a colon that introduces a removed paste is kept. The ingest pipeline then masks environment values.

Both types are registered with schemas in `minifactory-model`. `sources.toml` gets an optional `path` (the repository, or the folder of transcripts, default `~/.claude/projects`), and `minifactory events ingest` runs both adapters.

## Checklist

- Transcript with a 200-line pasted log and a diff yields the human's sentences only, with an environment value masked: `a_transcript_yields_the_humans_sentences_only_and_masks_the_environment`.
- Scratch repository with a commit, a merge and a revert yields the matching events once when run twice: `a_repository_yields_a_commit_a_merge_and_a_revert_once` (second run: 0 written, all duplicates).
- Review round: sidechain and slash-command entries are skipped, the `index` diff line needs its hash shape, the missing transcript folder is named. Indented lines are dropped as code on purpose, so indented human prose is lost.
- Tests of `minifactory-events` and `minifactory-model` pass, `cargo fmt` applied. `cargo test -p minifactory-events -p minifactory-model` passes (with the duckdb CLI on PATH). Clippy, the full suite and the other repository checks were not run here, by the project's method; CI runs them.

## Notes

The mission text mentions the OTLP receiver and session cost; those belong to MIS-0202 and are untouched. Pasted-block detection is a heuristic (the 6-line threshold is `PASTE_LINES`).
