# MIS-0122 notes

## Milestone 1: Store::unsent, excludes_local_dir
status: done
tests commit: 76d5b87
code commit: 13a6af9
ruling: each successful push records the tracking ref of the refs it sent (`record_sent`, `record_deleted`); sync's push reads `git push --porcelain` to record only the refs that landed.
ruling: recording failures are swallowed with a comment: the push already happened, and an unrecorded ref only reads as unsent until the next sync.

## Milestone 2: launch readiness
status: done
tests commit: cffc86e
code commit: 4226dbd
ruling: the coder is always launchable (DEC-0029); a refused file refuses every role with the file's why and fix, taken from `Failure::json_value`, since `failure.rs` is outside touches.

## Milestone 3: facts of the page
status: done
tests commit: 2c8cdca
code commit: 03b37d3
ruling: `rules::outcomes` is the one function `rules check` and the page read; output unchanged.
ruling: a corrupt project drive ref is a stray for the store, so it reads as missing.

## Milestone 4: the page and the warning line
status: done
tests commit: 63b7cca (15 tests failed there for their own reasons: the page and the warning row were not drawn)
code commit: d9bedb4
ruling: row 4 is drawn again after a ticket's card, since the card covers the sidebar from its fourth column; row 4 of the card is blank.
ruling: at 20 rows Settings takes the row of the first count, so both counts move down one row (low-2, low-1).
ruling: `Live` fills `Snapshot.project`; `status` and `view --all` do not.
next: review.
