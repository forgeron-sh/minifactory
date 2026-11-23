+++
id = "NB-0002"
status = "open"
source = "MIS-0001 review"
file = "crates/minifactory-model/src/progress/tests.rs"
commit = "5f25735"
+++

A model type that moves data from enum variants to fields can silently drop an in-flight assertion. Keep one assertion per intermediate state when you correct tests in a code commit.
