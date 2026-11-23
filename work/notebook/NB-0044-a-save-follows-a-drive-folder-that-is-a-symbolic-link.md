+++
id = "NB-0044"
status = "open"
source = "MIS-0008-review"
file = "crates/minifactory-store/src/drive.rs"
commit = "66cf5ba"
+++

Links inside the folder are refused, but the folder .minifactory/drives/<DRV> itself is read with std::fs::metadata, so a link there saves the files of whatever folder it points at. Check with symlink_metadata.
