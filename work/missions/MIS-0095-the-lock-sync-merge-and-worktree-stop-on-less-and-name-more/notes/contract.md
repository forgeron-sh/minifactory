Contract of MIS-0095, one row per checklist line. Variants and tests are in report.md, which keeps the same rows.

Rulings where the mission left room:
- The hold of the store lock reuses `Watch` (a `Listener` plus flags) in `session.rs`; the release drops it, then ends the process by the first signal caught (INT, TERM, HUP) with `signal_hook::low_level::emulate_default_handler`, only when no other listener remains.
- NB-0152 tests sit in `tests/store/sync.rs` and call `clean::saved_mission_drive_at`, made `pub(crate)`.
- `show` of a mission with a listed item missing skips the board (which refuses that state) and prints the entity alone; the mission assumed `show` already exits 0 there.
