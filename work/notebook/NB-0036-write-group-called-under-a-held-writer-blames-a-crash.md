+++
id = "NB-0036"
status = "open"
source = "MIS-0007 review"
file = "crates/minifactory-store/src/lock.rs"
commit = "c91776c"
+++

Store::write_group called while the same process holds a Writer waits 10 s and then says the lock was left by a crashed one. A doc line on Writer or a clearer error would save the next caller the wait.
