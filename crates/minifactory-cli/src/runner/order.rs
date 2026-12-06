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
        let total: i64 = (0..self.weights.len())
            .filter(|&index| has_work(index))
            .map(|index| i64::from(self.weights[index]))
            .sum();
        // Smooth weighted round robin: credit grows by weight, the richest is asked and
        // pays the total. It is exact over a full cycle and never lets one project wait
        // behind a long run of another. A tie goes to the earlier index, so the caller
        // lists the highest priority first.
        let mut best: Option<usize> = None;
        for index in 0..self.weights.len() {
            if !has_work(index) {
                continue;
            }
            self.credit[index] += i64::from(self.weights[index]);
            if best.is_none_or(|b| self.credit[index] > self.credit[b]) {
                best = Some(index);
            }
        }
        let best = best?;
        self.credit[best] -= total;
        Some(best)
    }
}
