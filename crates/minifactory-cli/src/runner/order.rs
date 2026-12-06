//! In which order a runner asks the projects of its machine for a job (DEC-0103).

use crate::machine::{Machine, Pool};

#[cfg(test)]
mod tests;

/// The projects a pool may serve, as indexes into `machine.projects`.
pub fn projects_of(machine: &Machine, pool: &Pool) -> Vec<usize> {
    let _ = (machine, pool);
    Vec::new()
}

/// A weighted rotation over projects.
#[derive(Debug, Clone)]
pub struct Rotation {
    weights: Vec<u32>,
    credit: Vec<i64>,
}

impl Rotation {
    pub fn new(weights: &[u32]) -> Self {
        Self {
            weights: weights.to_vec(),
            credit: vec![0; weights.len()],
        }
    }

    /// The next project to ask among those `has_work` accepts, or none.
    pub fn next(&mut self, has_work: impl Fn(usize) -> bool) -> Option<usize> {
        let _ = has_work;
        None
    }
}
