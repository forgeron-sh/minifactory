# Fix round 3: commands

## Stress (6 parallel copies, `drive.py`, `stress.patch` applied, scratch only)

Each copy calls the committed test 15 times; one call runs INT, TERM and HUP in turn and
stops at its first failing signal. So 90 calls per stress, up to 270 runs.

`python3 -I drive.py target/debug/deps/cli-<hash> crates/minifactory-cli <out> 6`

- Test of `91cf065` on the code of `c1d10f1`: 7 of 90 calls FAIL, 83 OK. All 7 on the new assertion:

```
INT after the coder: a run started at tick 16032, after the kill at 16031 ([16006, 16032], ["coder", "reviewer"])
HUP after the coder: a run started at tick 17308, after the kill at 17307 ([17273, 17308], ["coder", "reviewer"])
INT after the coder: a run started at tick 18001, after the kill at 18000 ([17970, 18001], ["coder", "reviewer"])
TERM after the coder: a run started at tick 16525, after the kill at 16524 ([16492, 16525], ["coder", "reviewer"])
INT after the coder: a run started at tick 15863, after the kill at 15862 ([15831, 15863], ["coder", "reviewer"])
TERM after the coder: a run started at tick 18582, after the kill at 18581 ([18547, 18582], ["coder", "reviewer"])
TERM after the coder: a run started at tick 17736, after the kill at 17735 ([17702, 17736], ["coder", "reviewer"])
```

- At `532d52b` (fix), first stress: 89 OK, 1 FAIL, the fixture's `git commit` refused by the sandbox's commit-signing server (`signing server returned status 502`), before `orchestrate` ran.
- At `532d52b`, second stress: 90 of 90 OK.

## Checks at `532d52b`

```
FMT-OK
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 4.35s
workspace run 1
test result: ok. 142 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 324 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; 
test result: ok. 237 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 185 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
workspace run 2
test result: ok. 142 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 324 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; 
test result: ok. 237 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 185 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
workspace run 3
test result: ok. 142 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 324 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; 
test result: ok. 237 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 185 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; 
orchestrate run 1
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 309 filtered out; 
orchestrate run 2
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 309 filtered out; 
orchestrate run 3
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 309 filtered out; 
orchestrate run 4
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 309 filtered out; 
orchestrate run 5
test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 309 filtered out; 
```
