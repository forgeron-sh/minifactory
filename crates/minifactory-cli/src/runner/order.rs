//! In which order a runner asks the projects of its machine for a job (DEC-0103).

use crate::machine::{Machine, Pool};

#[cfg(test)]
mod tests;

/// The projects a pool may serve, as indexes into `machine.projects`.
pub fn projects_of(machine: &Machine, pool: &Pool) -> Vec<usize> {
    machine
        .projects
        .iter()
        .enumerate()
        .filter(|(_, project)| {
            project
                .pools
                .as_ref()
                .is_none_or(|pools| pools.contains(&pool.name))
        })
        .map(|(index, _)| index)
        .collect()
}

/// A weighted rotation over projects: one of weight p is asked p times for each time one of
/// weight 1 is asked, among the projects that have work.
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
        // The predicate is read once per project, so a closure that changes between reads
        // cannot make the credit drift.
        let ready: Vec<bool> = (0..self.weights.len()).map(&has_work).collect();
        let total: i64 = self
            .weights
            .iter()
            .zip(&ready)
            .filter(|(_, ready)| **ready)
            .map(|(weight, _)| i64::from(*weight))
            .sum();
        // Smooth weighted round robin: credit grows by weight, the richest is asked and
        // pays the total. It is exact over a full cycle and never lets one project wait
        // behind a long run of another. A tie goes to the earlier index, so the caller
        // lists the highest priority first.
        let mut best: Option<(usize, i64)> = None;
        for (index, (credit, (weight, ready))) in self
            .credit
            .iter_mut()
            .zip(self.weights.iter().zip(&ready))
            .enumerate()
        {
            if !*ready {
                continue;
            }
            *credit += i64::from(*weight);
            if best.is_none_or(|(_, richest)| *credit > richest) {
                best = Some((index, *credit));
            }
        }
        let (best, _) = best?;
        if let Some(credit) = self.credit.get_mut(best) {
            *credit -= total;
        }
        Some(best)
    }
}
