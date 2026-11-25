status: closed
tests commit: 23977ea   code commit: e96fe8a
counts: 9 new unit tests in src/run/tests.rs; 9 fail on 23977ea (stubs), 34/34 run:: pass on e96fe8a
ruling: Interrupted = a caught INT, TERM or HUP during the wait; why: without a timeout the terminal signals the session directly; if wrong: a session ended by the terminal reads exited instead
ruling: Ending::Exited.code is run's own exit code (128+n after a signal); why: record and run agree; if wrong: a reader sees 143 rather than "signal 15"
ruling: heartbeats scheduled on Instant, stamped with the system clock, never before the last record; why: a clock step back would make the model refuse the heartbeat or the end
surprise: the struct literal of a_config_reads_the_command_and_the_prompt needed the new field; evidence: 23977ea
next: none
