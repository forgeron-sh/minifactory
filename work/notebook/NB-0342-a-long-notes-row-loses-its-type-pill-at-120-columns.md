+++
id = "NB-0342"
status = "open"
source = "MIS-0117 review"
file = "crates/minifactory-cli/src/view/draw.rs"
commit = "8c537bf"
kind = "defect"
actor = "normal use"
evidence = "reproduced"
disposition = "none"
+++

At 120 columns the longest Notes rows (an acknowledged alert with a grade) lose their type pill: `draw_list` drops the leftmost pill first when the pills do not fit. The type is the pill a reader of Notes needs most; dropping the scope or the status first would keep it.
