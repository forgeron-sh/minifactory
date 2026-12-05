# Report MIS-0197

## What was built

The view now shows the template and the delta of a decision, and the Product.

- **Decisions page.** A row carries the decision's kind and size as pills, and the delivery or strategic initiative a plan decision authorizes. `ledger::Ledger` also reads the project's Product.
- **Decision ticket.** It opens on two tabs. Decision shows decided, gain, risk, size with its meaning, review_if and from, then what it authorizes, why it returned to draft, and the prose last. A decision without a template keeps "No text.". Delta groups the drafts by page (Identity, Glossary, Features) with `+`, `~` and `-` marks and the version each was written on, or says "No delta.". `v` and `x` are the existing accept and reject acts, and accepting applies the delta on the server (MIS-0194).
- **Inbox.** A proposed decision with a template reads `proposed <kind> <size>`.
- **Product page.** New `Page::Product` under Knowledge, key `5`, opening on Features, with Glossary and Identity reached by Tab and Shift-Tab. Ended entries are not listed.

## Checklist

- Decision tab before the prose, Delta tab grouped by page, Product opening on Features: `a_decision_opens_on_decision_and_delta_with_the_template_before_the_prose`, `the_product_page_opens_on_features_and_tab_steps_through_the_three_sections`, `a_decision_without_a_template_keeps_its_text_and_an_empty_delta`, `a_decision_row_names_its_kind_its_size_and_what_it_authorizes`, `a_proposed_decision_in_the_inbox_says_its_kind_and_size` and `the_product_page_of_a_project_with_no_product_says_so`, all in `view/product_tests.rs`.
- Local gates: `cargo fmt`, and `cargo test -p minifactory-cli --bin minifactory view::` (427 passed). Clippy and the rest are left to the CI.

## Things to know

- Adding a page moved the sidebar order, so the sidebar tests of `pages_tests`, `shell_keys_tests` and `shell_tests` now expect Knowledge and Product after Decisions.
- Product rows cannot be opened as tickets yet; the page lists only.
- Not run locally: the tests that need the `duckdb` binary.
