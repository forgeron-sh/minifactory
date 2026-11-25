status: closed
tests commit: fabc77b   code commit: 5e2d696
counts: 6 new tests, 6 fail at fabc77b (empty command), 6 pass at 5e2d696; cli 200 pass
surprise: two defects in the new tests, fixed in 5e2d696: log JSON names each event's kind twice; refs compared against a snapshot taken before the test's own caps change
ruling: show prints the caps on the content line ("content: ...; caps: N bytes, N files") and as a top-level "caps" object in JSON; why: show's detail is one line
ruling: zero is refused by the model's Refusal::ZeroCap, not by clap; why: one rule in one place
next: none
