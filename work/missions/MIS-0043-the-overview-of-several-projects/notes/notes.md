# MIS-0043 notes

- M1 done: tests 7c, code next commit; 13 unit tests.
- M2 done: model + printed overview; 7 unit tests, 6 end-to-end tests.
- M3 done: board_in/show_in split, Snapshot.repository, detail(snapshot, id); 3 new tests.
- M4 done: overview/screen.rs, Exit::Interrupt, interrupts(); 12 screen tests, 1 view test.
- Ruling: JSON counts of an unreadable project are null.
- Ruling: Ctrl-C is caught in view::event_loop before App::press, so app.rs press is untouched (app.rs changed only in open and refresh).
- Ruling: the store is not Clone, so the Snapshot keeps the directory it was opened from and detail re-opens it.
- Surprise: a junk ref is a stray, not a read failure; the unreadable-store tests delete the object a mission ref points to.
- next: final checks, report.
