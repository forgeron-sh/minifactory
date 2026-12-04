+++
id = "DEC-0077"
title = "A release gathers deliveries and missions; its bump and notes come from their product deltas and closed tickets; it freezes, its candidate is checked on its exact commit, and a human cuts it"
status = "accepted"
kind = "process"
+++

## Context

Nothing in the store says which missions make a version, what changed for users, or when a version is ready. The tag and the GitHub release are written by hand, if at all.

With product deltas (DEC-0069) and tickets that a mission closes (DEC-0065), most of what a release says can be computed: Changesets computes the bump and the notes from intent recorded with the work.

## Choice

- A release is named by its version and goes `planned` → `frozen` → `candidate` → `released`.
- It gathers deliveries and missions. Its bump follows the product deltas of its missions: a removed or changed live feature is a major bump, an added feature a minor one, and the rest a patch. The skeleton of its notes is written from the same deltas, and its Fixed list from the tickets its missions close.
- Freezing it moves its unfinished missions to the next release, as Linear does by default.
- A candidate runs every outcome check of the Product on its exact commit.
- Cutting it is a human gate that stays `human` (DEC-0074). The factory then writes the tag and the GitHub release, which is a view, never the source. The Product is frozen at that version (DEC-0069).

## Consequences

- The view shows Releases under Build; a release opens on its scope, its notes and its outcomes.
- `minifactory release freeze` and `minifactory release cut` are the human's commands.
- A feature's history names the first release it shipped in.
