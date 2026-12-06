+++
id = "NB-0001"
status = "fixed"
source = "MIS-0001 review"
file = "crates/minifactory-model/src/progress.rs"
commit = "f3c7251"
+++

An id that will become a folder name must exclude `.` and `..`. Check every id alphabet against the layout that will use it. (`ItemId` accepted both; fixed by MIS-0002 milestone 1 and confirmed by its review.)
