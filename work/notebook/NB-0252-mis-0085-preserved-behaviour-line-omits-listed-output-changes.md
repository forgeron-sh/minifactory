+++
id = "NB-0252"
status = "obsolete"
source = "MIS-0085 review 1, note 1"
file = "crates/minifactory-cli/tests/cli/initiatives.rs"
commit = "b59d772"
kind = "design"
actor = "normal use"
evidence = "reproduced"
disposition = "obsolete: the write-mission skill 2.2.0 asks the author to name every test a mission makes false (DEC-0094, MIS-0111); MIS-0094"
+++

Read word for word, the checklist line "Preserved behaviour" of MIS-0085 allows only three kinds of change to an existing test: dropped `--lifetime` arguments, `Scope::Shared` renamed, and the created lines. Milestone 4 requires new output for `initiative activate` and `show <INI-ID>`, so five existing tests in `initiatives.rs` had to change, and a sixth changed because a drive number moved. The review counted only the sixth toward the "more than five" stop condition. A mission whose milestone changes an output should list the tests that assert that output in its preserved-behaviour line.

Author guidance for `write-mission`: when a milestone changes an existing output, name it in the preserved-behaviour line. One sentence in the skill.
