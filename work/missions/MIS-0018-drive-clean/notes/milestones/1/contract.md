# Milestone 1 contract: the cleaned state in the model

| Requirement | Variants | Test (crates/minifactory-model/src/drive/tests.rs) |
| --- | --- | --- |
| `DriveEvent` gains `Cleaned`; the snapshot records that it was cleaned | the event applied to a drive never cleaned | `a_cleaned_event_records_when_the_drive_was_cleaned` |
| A drive read back from before this mission reads as not cleaned, and writes no new field | old JSON without the field; a drive never cleaned serialises as before | `a_drive_never_cleaned_reads_and_writes_as_before` |
| May clean only a `mission` drive whose owning mission is `done` or `abandoned` | done; abandoned; own drive (`Mission::drive`) and a declared one, same rule since the store passes the owners | `a_mission_drive_of_a_done_or_abandoned_mission_may_be_cleaned` |
| Refused: permanent | permanent with a done owner; permanent with no owner (the notebook) | `a_permanent_drive_is_never_cleaned` |
| Refused: no finished owning mission, with its state | draft, ready, running, review, problem (each); no owner at all | `a_drive_of_an_unfinished_mission_is_refused_with_its_state`, `a_drive_no_mission_owns_is_refused` |
| Refused: already cleaned | cleaned drive with a done owner | `a_cleaned_drive_is_refused_as_already_cleaned` |
| Applying `Cleaned` twice is refused | second `Cleaned` | BLOCKED: `Snapshot::apply` returns `progress::Refusal`, defined in `progress.rs`, outside `touches`; no variant of it names a drive. |

Ruling: owners are passed as `(MissionId, MissionState)` pairs; with several owners, every one must be finished (the first unfinished one is named). Why: never delete content a running mission still reads; the Scope excludes shared drives whose missions differ. If wrong: a shared mission drive with one finished and one running owner is refused instead of cleaned.
Ruling: order of reasons is permanent, already cleaned, no owner, unfinished owner. Why: a permanent drive is never cleanable whatever else holds; a second human must be told the drive was cleaned (accepted risk).
Ruling: `Cleaned { at }` carries the time, since DEC-0014 asks the refusal to say when.
