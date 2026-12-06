+++
id = "NB-0043"
status = "fixed"
source = "MIS-0008-review"
file = "crates/minifactory-store/src/drive.rs"
commit = "66cf5ba"
+++

A drive tree holding a file and a folder of the same name, or two names that differ only by case on a case-insensitive file system, passes every check of verify_contents, and its restore fails with an I/O error. The restore writes nothing outside its staging folder.

Fixed by MIS-0044 (`4d91fd0`, valid at review 1, 2026-11-27).
