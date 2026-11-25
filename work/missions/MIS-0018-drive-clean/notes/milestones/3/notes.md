status: closed
tests commit: a37ddb3   code commit: a6c240b
counts: 6 new tests, 6 failed at a37ddb3, all pass at a6c240b
ruling: a test asserted the authority hook's text; reason() keeps git's error lines only; the assertion now checks the drive and the remote are named (a6c240b)
ruling: clean with an authority fetches first; a refused clean may so have forwarded refs from the authority, though the clean itself writes nothing
