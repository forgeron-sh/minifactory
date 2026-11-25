status: closed
tests commit: fb39d15   code commit: f0fea01
counts: 8 new tests, 8 fail on the stub (output: scratchpad run, all 8 listed as failed), 8 pass after
ruling: absoluteness judged on bytes; why: the Windows rule must be tested on Linux; if wrong: an odd Windows path form is accepted or refused
surprise: f0fea01 builds with dead-code warnings until 186eda2 wires the function in; evidence: cargo check on f0fea01
next: none
