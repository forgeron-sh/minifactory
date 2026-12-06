+++
id = "NB-0320"
status = "open"
source = "MIS-0107 review 1, note 1"
file = "crates/minifactory-store/src/lock.rs"
commit = "d0801d9"
kind = "risk"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "none"
+++

`Store::with_lock_wait(Duration::MAX)` (a caller who wants to wait forever) makes `Store::lock` panic at `Instant::now() + self.lock_wait` instead of waiting or returning an error. Reproduced from a scratch crate: `store.writer()` on a held store lock panicked. Nothing in the repository sets such a wait; the CLI does not expose the setting and the mission names only shorter waits, so it does not block.

A later mission that exposes the wait through the CLI would use `checked_add` and treat overflow as no deadline, or cap the setting. A few lines.
