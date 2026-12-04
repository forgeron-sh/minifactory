status: closed
tests commits: ce3fae7 (m1), f81c69b (m2), 1d18623 (m3, m4)   code commits: 90bd2a8 (m1), b7b2099 (m2), see git log (m3, m4)
surprise: `show <MIS>` already drew the board, which fails with an item missing; evidence: read.rs test first run, "cannot read the board of MIS-0001"
surprise: the garbage file at a cleaned content ref does not make git fail once `^<ref>` is in the refspec; evidence: tests/store/sync.rs
next: none
