status: tests committed
counts: 20 tests fail on the stubs (13 view tests of milestone 2 and 7 view::tests that the panic test leaves in a deleted directory, which is NB-0138 showing)
ruling: the pty end-to-end test is not written; a pty needs a new dependency or the `script` binary. The restore path is tested with a World that has caught TERM (`the_terminal_is_given_back_when_a_signal_ends_the_loop`), and a real run under `script` is done by hand and its output goes in the report; why: the mission allows it
ruling: drawing tests of the input, confirmation and result lines already pass: milestone 1's code draws them because its tests read the screen; they are kept as the drawing coverage milestone 2 asks for
next: code: footer keys, strays, read-only text, detail text, signals in the loop, Keys slices, here guard
status: code committed
counts: 13 view tests of milestone 2 plus 1 cli test; view suite 50 pass five runs in a row, whole workspace passes
surprise: the first versions of two tests reused keys made for another store, or replayed an act on a store it had changed; the order of the waiting rows follows the commit second, so keys are made for the store they are played on
evidence: real run under `script`: TERM exit 143, HUP 129, INT 130, each with the alternate screen left and the cursor shown (scratchpad pty/out-*.txt)
next: report.md
