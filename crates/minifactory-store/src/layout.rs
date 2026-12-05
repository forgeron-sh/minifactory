//! Where Minifactory keeps its files in a working tree.

/// The folder, at the root of a working tree, that holds what Minifactory materializes
/// there: `drives/<DRV-NNNN>/` for each drive. `init` excludes it from the code's history.
pub const LOCAL_DIR: &str = ".minifactory";
