status: closed
tests commit: 87db32a   code commit: 90d0968
counts: 9 new tests, 9 pass
ruling: up/down move inside a section and wrap, Tab goes to the next section that has a row; why: DEC-0027 says up/down move the selection and Tab moves between sections; if wrong: one function in view/model.rs
ruling: detail() calls read::board and read::show, which open the repository of the current directory; why: read.rs is outside touches, so the reuse goes through their public entry points; if wrong: unit tests that open a detail take a lock and change directory, and a view started in one repository reads details from the directory it is run in (the same one)
ruling: a done mission is in Queued as well as in Recently done; why: queue_of carries `done` for its merge and the view mirrors it; if wrong: filter in read()
ruling: Recently done orders by the time of the head commit (store.written_at), the higher number first on equal times; why: the inbox uses the same time for "since"
surprise: the first tab test assumed Queued is empty with one done mission; evidence: it is not (queue.rs `carried`); the test changed its fixture, not an assertion
next: none
