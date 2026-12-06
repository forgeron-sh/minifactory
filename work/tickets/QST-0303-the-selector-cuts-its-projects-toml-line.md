+++
id = "QST-0303"
type = "QST"
title = "The selector's one line about projects.toml (missing or invalid) is cut with … at the box's width"
status = "open"
priority = ""
source = "NB-0303, MIS-0101 review 1, selector line"
closed_by = ""
blocking = false
+++

## What

The selector's one line about `projects.toml` (missing or invalid) is cut with `…` at the box's width. With a long configuration path at 120 columns, `no projects.toml: create <path>` loses the file's name, and `cannot use <path>/…` loses the reason. The mission asks for "one line naming the file's path". Normal home directories are shorter, so this shows with deep paths only.

A later mission cuts the middle of the path instead of the end, or wraps the line to two rows; small.

## Where

- Note: `work/archive/notebook/NB-0303-the-selector-cuts-its-projects-toml-line.md` (kind `question`)
- File: crates/minifactory-cli/src/view/draw.rs
- Commit: 933e05e
- Actor: normal use
- Evidence: reproduced
- Disposition: none
