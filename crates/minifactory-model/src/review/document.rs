//! `review.md` written from the findings and verdicts (DEC-0086): it opens on the verdict,
//! then the blocks with trigger and proof, the chores and the coverage, then the tickets.

use super::rereview::BlockStatus;
use super::{Coverage, FindingNumber, Outcome, Tracked, Verification, needs_human, verdict};
use crate::id::MissionId;

/// A finding with the verifier's answer and what became of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verified {
    pub tracked: Tracked,
    pub check: Verification,
    pub outcome: Outcome,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReviewDocument {
    mission: MissionId,
    head: String,
    findings: Vec<Verified>,
    coverage: Coverage,
    earlier: Vec<(FindingNumber, BlockStatus)>,
}

impl ReviewDocument {
    /// `earlier` holds the status of each block of the previous brief on a re-review.
    pub fn new(
        mission: MissionId,
        head: &str,
        findings: &[Verified],
        coverage: Coverage,
        earlier: Option<&[(FindingNumber, BlockStatus)]>,
    ) -> Self {
        Self {
            mission,
            head: head.to_owned(),
            findings: findings.to_vec(),
            coverage,
            earlier: earlier.map(<[_]>::to_vec).unwrap_or_default(),
        }
    }

    pub fn render(&self) -> String {
        let pairs: Vec<(Outcome, Verification)> = self
            .findings
            .iter()
            .map(|found| (found.outcome.clone(), found.check.clone()))
            .collect();
        let outcomes: Vec<Outcome> = pairs.iter().map(|(outcome, _)| outcome.clone()).collect();
        let verdict = verdict(&outcomes, &self.coverage, needs_human(&pairs));
        let mut text = format!(
            "# Review of {} at {}\n\nVerdict: {verdict}\n",
            self.mission, self.head
        );
        let of = |wanted: fn(&Outcome) -> bool| -> Vec<&Verified> {
            self.findings
                .iter()
                .filter(|found| wanted(&found.outcome))
                .collect()
        };
        let blocks = of(|outcome| matches!(outcome, Outcome::Block));
        let chores = of(|outcome| matches!(outcome, Outcome::Chore));
        let tickets = of(|outcome| matches!(outcome, Outcome::Ticket(_)));
        if blocks.is_empty() && chores.is_empty() && tickets.is_empty() {
            text.push_str("\nNo finding.\n");
        }
        if !self.earlier.is_empty() {
            text.push_str("\n## Earlier blocks\n\n");
            for (id, status) in &self.earlier {
                push_line(&mut text, format_args!("- {id} {}", status.as_str()));
            }
        }
        if !blocks.is_empty() {
            text.push_str("\n## Blocks\n\n");
            for found in blocks {
                let finding = &found.tracked.finding;
                push_line(
                    &mut text,
                    format_args!("- {} {}", found.tracked.id, finding.title),
                );
                push_line(
                    &mut text,
                    format_args!(
                        "  Trigger: {}, {}:{}-{}",
                        finding.actor.as_str(),
                        finding.path,
                        finding.lines.first(),
                        finding.lines.last()
                    ),
                );
                let proof = if found.check.reproduced {
                    "a test that fails at the reviewed commit"
                } else {
                    "read only"
                };
                push_line(
                    &mut text,
                    format_args!("  Proof: {proof}. Verifier: {}", found.check.reason),
                );
            }
        }
        if !chores.is_empty() {
            text.push_str("\n## Chores\n\n");
            for found in chores {
                push_line(
                    &mut text,
                    format_args!("- {} {}", found.tracked.id, found.tracked.finding.title),
                );
            }
        }
        text.push_str("\n## Coverage\n\n");
        push_line(
            &mut text,
            format_args!(
                "Stages run: {}, failed: {}, findings refuted: {}",
                self.coverage.stages_run, self.coverage.stages_failed, self.coverage.refuted
            ),
        );
        if !tickets.is_empty() {
            text.push_str("\n## Tickets\n\n");
            for found in tickets {
                push_line(
                    &mut text,
                    format_args!("- {} {}", found.tracked.id, found.tracked.finding.title),
                );
            }
        }
        text
    }
}

fn push_line(text: &mut String, line: std::fmt::Arguments<'_>) {
    text.push_str(&line.to_string());
    text.push('\n');
}
