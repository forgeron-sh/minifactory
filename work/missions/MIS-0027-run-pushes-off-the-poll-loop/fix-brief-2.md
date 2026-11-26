# MIS-0027 fix brief 2

Mission MIS-0027, reviewed commit `c110104`, round 2 of 3. Review 2 is `not valid` with one blocking finding.

Items in working order: 2.1.

Everything not listed here is a note in the notebook, and is not to be touched in this round.

Keep every existing assertion.

### Item 2.1: a push in flight does not leave a cleaned drive's content on the authority

- **Blocks because:** fix brief 1, item 1.1, Expected: "The rules of today's push are unchanged: … cleaned content never sent." DEC-0014: a clean deletes the drive's content "here and on the authority". `Store::push` now sends refs read before a clean that runs while the push is in flight.
- **Evidence:** at `c110104`, `notes/review-2/repro-c.rs` appended to `tests/store/clean.rs`: the authority's `pre-receive` sleeps 3 s on the first push; `Store::push` runs on a thread; `clean_drive(id, at, Some("origin"))` runs during the sleep and returns `Ok`. Then:
  ```
  REPRO-C here: content None; authority: drive cleaned true, content Some("14a56d7a…")
  ```
  At `5ca0259` (old push) the authority's content is `None`.
- **Actor:** a human runs `minifactory drive clean` while a `run` session in the same repository pushes to a slow authority, and the cleaned drive holds a save that has not reached the authority yet.
- **Expected:** once `Store::push` returns, whatever it returns, the authority holds no content ref of a drive that is cleaned in the local store, for a clean that ran at any time between the push's read of the refs and its end: before the git push reached the authority, while the authority processes it, or after it landed. The other rules of the push stay as fix brief 1 states them, and `sync` is unchanged.
  - Suggestion: after the git push, take the lock again, and for each content ref the push sent whose drive is now cleaned, delete it on the authority, as `push_clean`'s second step does. The fixer owns the design.
- **Scope:** `crates/minifactory-store/src/transport.rs` (`push` and the private helpers it calls), `crates/minifactory-store/tests/store/sync.rs`. `tests/store/clean.rs` is outside `touches`: the helpers of `clean.rs` it needs are copied into `sync.rs` or replaced by those of `drives.rs`.
- **Proof of done, tests written first, each failing at `c110104`:**
  - In `tests/store/sync.rs`, REPRO-C as a test: a drive of a done mission, saved, its content never on the authority; a push whose authority waits 3 s after receiving its commands; a clean with the authority during that wait. After the push returns, the authority has the drive's `Cleaned` event and no content ref.
  - The same with the clean run while the authority's transport has not answered yet (the wait in `receivepack`, before the advertisement). This one may already pass at `c110104`, because the push is then refused as a whole; it stays as a guard.
  - The next reviewer runs the store tests five times, `sync::` and `clean::`, then the full checks and the `run` end-to-end tests five times.
- **Non-goals:**
  - The `git push` process that `run` abandons when it exits, landing after a clean: review 2, note 1. A fix inside `Store::push` cannot reach it.
  - Another clone pushing the content between the clean's fetch and its push: NB-0074.
- **Depends on:** nothing.
