+++
id = "NB-0259"
status = "fixed"
source = "MIS-0088 review 1, note 3"
file = "crates/minifactory-cli/tests/cli/init.rs"
commit = "6ddc5b6"
kind = "risk"
actor = "normal use"
evidence = "reproduced"
disposition = "fixed by MIS-0094"
+++

`a_bare_repository_gets_no_rules_file_and_the_json_says_null` asserts `json["rules"].is_null()`, which also passes when the key is absent. It passes on the code before the mission (1840ddf). This is the same pattern as NB-0182. The code does print `"rules":null`, checked by hand in a bare repository.

One line: assert that the key is present, then that it is null. The same applies to NB-0182.
