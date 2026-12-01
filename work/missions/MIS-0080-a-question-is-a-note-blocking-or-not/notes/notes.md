# MIS-0080 notes

milestone 1: status closed; tests commit ca3f79b; code commit ad37103; 13 model + 5 store tests failed on the stub
milestone 2: status closed; tests commit 5e30a61; code commit 7b8a74a; 11 e2e tests failed on the stub
milestone 3: status closed; tests commit baad2ff; code commit 8ab6dc1; 6 unit + 3 e2e tests failed before the code
milestone 4: status closed; tests commit f6ff2fb; code commit b3d5e18; 4 e2e + 3 view unit tests failed before the code
milestone 5: status closed; tests commit 19a9b4f; code commit 93103f1; 8 notes + 3 questions e2e tests failed on the stub
ruling: a stored human question with a session reports HumanWithSession (author check before the blocking check); why: author.check runs first as in write; if wrong: only the issue variant of one store test changes
ruling: show prints `mission project` and `session -` in plain and JSON (strings, not null); why: the mission asks readers to print project and -; if wrong: a consumer wanting null reads scope instead
ruling: show prints non-entity links as `paths` lines (as show of a note), `path` lines in the human form
next: none
