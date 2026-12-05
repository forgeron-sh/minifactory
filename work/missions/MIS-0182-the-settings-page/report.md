# MIS-0182 report

This slice delivers the Settings page under Factory. The page lists three titled blocks: Agents (one row per role with its model and effort), Flow (the ten numbers, shown) and Gates (one row per gate with its policy, fixed gates marked). Enter on a gate row writes the next policy (`human`, `veto 1d`, `auto`, `human`), Enter on a role row writes the next model of `opus`, `sonnet`, `haiku`, and Enter on a fixed gate or a flow number changes nothing and says so. Writes go through the server's `change_settings` command as the human, so the server's refusals stay the only authority.

**Design calls.** The model list the page cycles is a constant in `view/factory.rs`, since Settings holds a model name and nothing lists the available ones. Flow numbers are shown but not cycled here: they need typed input, which belongs with the `settings` CLI command deferred from MIS-0180. The act is `Act::ChangeSetting`, carried by the same loop as the other acts, with no confirmation, as Enter on a Preferences row has none. The client got `settings` and `change_settings`, the one file outside `view/` this slice touches, which the mission's touches now list. Moving the gating workflow from `server.toml` into Settings, named in the mission's scope, is ruled out of this slice in the mission's scope: it changes the server's flow code, so it goes to a server slice.

**Checklist.**

- Enter cycles a gate `human` to `veto 1d` to `auto` to `human`, reading the server after each press: `enter_on_a_gate_cycles_human_veto_auto_human_in_the_store`.
- Enter on a role gives the next model, read back from the server: `enter_on_a_role_gives_the_next_model_in_the_store`.
- Enter on a fixed gate changes nothing and says so: `enter_on_a_fixed_gate_changes_nothing_and_says_so`; the row is marked fixed: `a_gate_row_gives_the_next_policy_and_a_fixed_one_is_marked`.
- The three blocks in order: `the_page_has_the_three_blocks_in_order`.
- Repository checks: `cargo fmt` clean. `cargo test -p minifactory-cli --bin minifactory view::` gave 415 passed and 5 failed, the five sidebar tests that said Settings was not built; after updating them, the pages, preferences, shell and factory tests gave `test result: ok. 66 passed; 0 failed`. Clippy and the rest are left to CI.
