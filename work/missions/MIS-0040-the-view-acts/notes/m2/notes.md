status: tests committed
counts: 20 tests fail on the stubs (13 view tests of milestone 2 and 7 view::tests that the panic test leaves in a deleted directory, which is NB-0138 showing)
ruling: the pty end-to-end test is not written; a pty needs a new dependency or the `script` binary. The restore path is tested with a World that has caught TERM (`the_terminal_is_given_back_when_a_signal_ends_the_loop`), and a real run under `script` is done by hand and its output goes in the report; why: the mission allows it
ruling: drawing tests of the input, confirmation and result lines already pass: milestone 1's code draws them because its tests read the screen; they are kept as the drawing coverage milestone 2 asks for
next: code: footer keys, strays, read-only text, detail text, signals in the loop, Keys slices, here guard
