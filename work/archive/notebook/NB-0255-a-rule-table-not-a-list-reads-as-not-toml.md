+++
id = "NB-0255"
status = "fixed"
source = "MIS-0087 review 1, note 1"
file = "crates/minifactory-model/src/rule/parse.rs"
commit = "6d8e614"
kind = "design"
actor = "plausible misuse"
evidence = "reproduced"
disposition = "fixed by MIS-0094"
+++

A file with `[rule]` (a table) instead of `[[rule]]` is refused as `NotToml`: "the rules are not valid TOML: rule must be a list of [[rule]] tables". The text is valid TOML, so the error kind and message mislead a little. It is still one cause and names the key.

A later mission could add a `RuleError` variant for it, a few lines.
