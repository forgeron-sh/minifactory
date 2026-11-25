status: closed
tests commit: 26096d7   code commit: 186eda2
counts: 5 new e2e tests, 5 fail on 26096d7; 30 of the 31 existing run tests also fail there, as their config moved; all 36 pass on 186eda2
ruling: warning through Output::warn; why: the existing warning path, main.rs is outside touches; if wrong: the human sees it after the session ends
ruling: refusal stays one line with a planted file; why: checklist asks one line; the fix names the planted file as not read
surprise: the_deadline_starts_after_the_config_is_read blocks on 26096d7 (old code never opens the FIFO); evidence: run of 26096d7 skipped it, noted in the commit message
next: none
