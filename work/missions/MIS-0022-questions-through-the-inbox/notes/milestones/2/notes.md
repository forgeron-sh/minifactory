status: closed
tests commit: 6fcca70   code commit: 3c7ff3c
counts: 6 new tests; they do not build on the tests commit (no Question arms, no Stored for Question), as in MIS-0020; 150/150 store tests pass on 3c7ff3c
ruling: a question created with an answer is stored open (Stored::create drops it); why: same as Session, the creation is the asking; if wrong: a Created record carrying an answer is accepted silently
ruling: mission_of returns None for a question; why: like a session, it names its mission but is no part of its board; if wrong: board groups would need it
next: none
