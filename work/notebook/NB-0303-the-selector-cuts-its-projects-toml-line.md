+++
id = "NB-0303"
status = "open"
source = "MIS-0101 review 1, selector line"
file = "crates/minifactory-cli/src/view/draw.rs"
commit = "933e05e"
kind = "question"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

The selector's one line about `projects.toml` (missing or invalid) is cut with `…` at the box's width. With a long configuration path at 120 columns, `no projects.toml: create <path>` loses the file's name, and `cannot use <path>/…` loses the reason. The mission asks for "one line naming the file's path". Normal home directories are shorter, so this shows with deep paths only.

A later mission cuts the middle of the path instead of the end, or wraps the line to two rows; small.
