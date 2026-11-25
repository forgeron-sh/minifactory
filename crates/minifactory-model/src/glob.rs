//! Matching a path against a glob of a mission's `touches` (DEC-0015).

/// Whether `path` matches `glob`.
pub fn matches(_glob: &str, _path: &str) -> bool {
    false
}

#[cfg(test)]
mod tests;
