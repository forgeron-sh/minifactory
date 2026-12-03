+++
id = "NB-0254"
status = "fixed"
source = "MIS-0086 review 1"
file = "crates/minifactory-model/src/drive/content.rs"
commit = "e7c42e1"
kind = "question"
actor = "normal use"
evidence = "read only"
disposition = "fixed by MIS-0094 (DEC-0053)"
+++

A file named exactly `.png` (extension only, empty stem) with a PNG signature is accepted as an image: "ends with one of its extensions" allows it. Harmless; for the human whether a name needs a stem.
