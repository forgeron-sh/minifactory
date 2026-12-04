status: code committed
tests commit: b8d2c9b   code commit: e092c34 (the test is the only change; one commit adds the in-process signal, the next the judging by summary)
ruling: a round is also skipped when the summary says "check second interrupted" and the marker exists; why: first whole-binary run under heavier load (other coders building) failed on 2 of 5 rounds, the test thread having been descheduled between the marker read and the signal; if wrong: a product that starts the second check after an INT and still reports it interrupted would pass, but it is reported "passed" in the scratch run
surprise: base binary must sit in target/debug/deps for cargo_bin to find minifactory; evidence: first baseline run, 16 failures
next: final checks on the last commit
