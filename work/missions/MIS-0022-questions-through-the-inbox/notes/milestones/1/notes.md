status: closed
tests commit: 8cea0ce   code commit: 6dfcc33
counts: 17 new tests; 13 failed on 8cea0ce, 17 pass on 6dfcc33
surprise: 4 pass on the tests commit: kind and id declarations live in that commit, and the stub accepts every agent role and 0..9 options; evidence: cargo test -p minifactory-model question on 8cea0ce
ruling: options compared byte-equal; why: "no two equal" read literally; if wrong: `yes` and `yes ` both accepted
ruling: the model also refuses a blank answer and validates it in a stored snapshot; why: the milestone says the answer's text is not blank; if wrong: none
next: none
