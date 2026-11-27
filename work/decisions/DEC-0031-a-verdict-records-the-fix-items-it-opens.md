+++
id = "DEC-0031"
title = "A not valid verdict records the identifiers of the fix items it opens, and the model refuses one that does not match its round"
status = "accepted"
kind = "architecture"
+++

## Context

A `not valid` verdict opens a round of fix items: the reviewer's findings, the fix brief, become `NewFix` changes in the same group as the verdict (`Board::declare`, `crates/minifactory-model/src/flow.rs`). The verdict event itself holds only the mission and the verdict. The round is then whatever fix item refs exist with that round.

So a fix item ref deleted with `git update-ref -d` is not seen as missing. The other items of the round done, the board reads the round as complete and the mission moves to review with the item never done (NB-0033). `Store::unreadable_items` (`crates/minifactory-store/src/read.rs`) finds only refs that still exist.

The supervising agent recommended that the verdict record its items. The human approved that recommendation on 2026-11-27 and delegated the writing of this decision. It is accepted on that delegation.

## Choice

- `MissionEvent::Verdict` gains the list of the identifiers of the fix items it opens, in the order of the findings.
  - A `not valid` verdict that opens a round lists every item of that round: the round's fix brief.
  - A `valid` verdict, and the `not valid` verdict after the last round, which opens no round, list none.
- The model refuses a group whose verdict list and `NewFix` changes differ: an item listed and not created, an item created and not listed, or an identifier listed twice. The refusal writes nothing.
- The mission's snapshot keeps the identifiers of its open round, so a reader still reads the state from the latest commit (DEC-0009).
- A board whose open round lacks one of those items is refused as a flow issue that names the item. The review of that round is never requested while one of them is missing or not done.
- A verdict stored before this decision has no list. It reads back as an empty one, and its round is checked as today.

## Consequences

- A deleted fix item ref stops the mission at the next read, naming the item, instead of letting the round read as complete. NB-0033 is settled by the mission that implements this decision.
- The fix brief file in the mission's drive stays the reviewer's text for the fixer. The model checks the identifiers only, never the file.
- Implementation is a later dedicated mission. It touches the model (`flow.rs`, the snapshot) and the reading of boards in the store.
- Rounds opened before that mission keep today's weaker check. Accepted: they are few, and `verify` still names an unreadable item.
