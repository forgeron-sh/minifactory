# MIS-0243 report

This slice adds accounts, isolation and tags to `machine.toml`, the shipped model catalog with its resolver, and the slot counter that keeps a runner within an account's limit.

`catalog/models.toml` lists id, provider, aliases, class and abilities, and `minifactory-model/src/catalog.rs` reads its text (no I/O). A class word resolves to the first model of that class in file order, so the order of rows is meaningful and the file says so. A class word as an alias, a name used twice and an empty id are refused. `Resolution` is re-exported as `ModelResolution` because the flow module already exports `Resolution`.

In `machine.rs`, `[[account]]` has name, provider, billing and an optional `slots` (none means no limit). A pool names an `account`, which is required once any account is declared and refused when absent from the file. `isolation` defaults to `worktree`, `tags` default to none. A file with no account gives each pool an implicit metered account named after the pool, which is not written back by `to_toml`. `machine show` prints each account with slots used and free, and a warning for each model the catalog does not know. Used slots are always 0 for now, because only a runner knows them; `show_lines` takes the counts so MIS-0169 can pass them. `machine setup` asks for accounts, then the account, isolation and tags of each pool.

`runner.rs` holds `Slots`, built from a machine, and `try_acquire(pool)`, which takes a slot of the pool and of its account or says which is full. The slot is given back when the permit drops. No runner exists yet, so the module is marked dead code outside tests until MIS-0169 calls it.

## Touches widened

`crates/minifactory-cli/src/main.rs` declares `mod runner;`, so it was added to the touches under Ely's authorization of 2026-12-05 (message cmsg_01AQRAMNgk9Rom14CVokWNoANdfQr4mJZSt6VnnuDPtsL1). The first CI run failed on this alone.

## Tests removed

None. Two existing tests changed: `slots = 3` of the second pool of the fixture became `slots = 2` so the key stays unique for the tests that replace it, and the cloud setup test gained the new answers.

## Checklist

- Refusals on one line: `account_pool_isolation_and_billing_keys_are_each_refused_with_key_value_and_form`, `a_pool_without_an_account_is_refused_when_accounts_are_declared`, `account_names_are_unique_and_tags_are_words`.
- No `[[account]]`: `a_machine_file_with_no_account_gives_each_pool_a_metered_account_of_its_own`.
- Resolver: `an_alias_its_id_and_its_class_are_the_same_model`, `an_unknown_name_is_a_warning_not_a_refusal`.
- Account limit: `two_pools_on_one_account_never_run_more_sessions_than_the_account_slots` (4 slots, two pools of 3, a fake agent).
- A model as one row: `a_model_added_as_one_row_resolves_with_no_code_change`.
- `cargo fmt` and the new tests pass locally; the full tests of both crates and clippy are CI's, by the project's rule for local gates, and are read from the last CI run of the PR.
- The catalog has no separate dated id for Opus: the id `claude-opus-5-5` is the full name, so the resolver test covers alias, id and class.
- An implicit account has the provider `unknown`, which the server must not treat as a real provider.
- The mission was set `ready` by this run, as asked by the coordinator.
