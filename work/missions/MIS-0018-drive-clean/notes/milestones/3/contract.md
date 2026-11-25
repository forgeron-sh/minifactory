# Milestone 3 contract: the authority and the other clones

| Requirement | Variants | Test (crates/minifactory-store/tests/store/clean.rs) |
| --- | --- | --- |
| `clean` pushes the drive ref with `Cleaned` first, then deletes the content ref on the authority | authority holds both after/before | `a_clean_with_an_authority_sends_the_event_then_deletes_the_content_there` |
| If the first push fails, nothing is deleted and the error says so | authority refuses the drive ref (hook refusing it) | `a_refused_event_push_deletes_nothing` |
| `fetch` drops a local content ref whose drive is cleaned and reports it | fetch alone | `a_fetch_drops_the_content_of_a_cleaned_drive` |
| `sync` drops it, the authority never gets it back; B's save is refused | sync | `another_clone_syncs_and_loses_the_content_and_the_authority_never_gets_it_back` |
| `push` never pushes the content ref of a cleaned drive | push alone from a clone that still holds it | `a_push_never_sends_the_content_of_a_cleaned_drive` |
| The order of the two writes on the authority | event on authority before content gone | checked in the first test: after the failed second step no state has content gone without the event (single pushes in order) |

Ruling: `clean` with an authority fetches first, so a second human sees the first's `Cleaned` and is refused as already cleaned (accepted risk names this outcome).
Ruling: when either authority step fails, the local content ref is kept and the error says `minifactory sync` finishes the clean; `sync` deletes on the authority the content ref of any drive cleaned here, in the same atomic push as the drive ref. Why: otherwise a clean interrupted after the event would leave the content on the authority for good, against DEC-0014. If wrong: sync does one deletion more than the mission names.
