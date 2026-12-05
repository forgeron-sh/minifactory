//! When `run` saves a drive's folder while its session runs (DEC-0020): the folder is
//! listed every [`SCAN`], and saved once it changed and then stayed unchanged for
//! [`QUIET`]. The decisions take their instants from the caller, so no clock is read
//! here; [`list`] is the one function that touches the disk.


#[cfg(test)]
mod tests;
