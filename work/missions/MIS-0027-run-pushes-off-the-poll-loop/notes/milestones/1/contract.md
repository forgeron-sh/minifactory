# MIS-0027 milestone 1: contract

| Requirement | Variants | Test (`crates/minifactory-cli/src/run/push/tests.rs`) | Guards a fix |
| --- | --- | --- | --- |
| A new module `run/push.rs`, declared in `run.rs`, runs pushes on a thread of its own | one thread per pusher; pushes never on the caller's thread | `a_request_returns_at_once_while_a_push_sleeps` (the caller returns while the push sleeps, so the push runs elsewhere) | new code |
| request a push: never blocks the caller | a request while idle; a request while a push runs | `a_request_returns_at_once_while_a_push_sleeps` (both: the first request starts a sleeping push, the second is made during it) | new code |
| at most one push at a time; a request during a push gives exactly one more push, however many requests came in | one request during a push; five requests during a push; no push after the last one completes | `five_requests_during_one_push_give_exactly_one_more` (count 2 after the wait, still 2 later; never two at once) | new code |
| report failures: each failed push reported once, as a warning, the next time the caller asks | a failure; asking again; a later success adds nothing | `a_failed_push_is_reported_once` | new code |
| finish: requests a last push, waits for every requested push up to a limit, reports whether all completed | a push in progress and the last one, complete; a push past the limit, incomplete, returns at the limit | `finish_waits_for_a_push_in_progress_and_the_last_one`, `finish_returns_at_its_limit_when_a_push_outlasts_it` | new code |
| The thread works on a store handle it can use from its own thread; the coder names how in the report | — | milestone 2's end-to-end tests; the pusher takes a `Send` closure (ruling below) | — |
| Unit tests written first, with a fake push that sleeps and counts | — | every test above uses `Fake` | — |
| Leaves the wiring to milestone 2 | — | no change to `Recorder` in this milestone | — |

Rulings:
- The pusher takes any `FnMut() -> Result<(), String> + Send + 'static`, so the unit tests give it a fake and `run` gives it a closure owning a second `Store` opened on the same repository. A `Store` holds a `gix::Repository`, which is `Send` but not `Sync`: a second handle moved to the thread, never a shared one.
- `finish` takes `&mut self` so failures from the last pushes can still be asked for afterwards.
- A pusher dropped without `finish` tells its thread to stop after the push in progress, so no thread waits forever.
