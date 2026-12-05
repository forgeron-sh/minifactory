use super::*;
use crate::review::{Category, Lens, Lines, RawFinding, merge, verdict};
use crate::entity::Difficulty;
use crate::note::{Actor, Effort, Severity};

fn runs() -> DefectRuns {
    DefectRuns::new(1, 2, 3).unwrap()
}

fn count(plan: &[Launch], stage: Stage) -> usize {
    plan.iter().filter(|launch| launch.stage == stage).count()
}

#[test]
fn a_high_mission_launches_three_defect_runs_and_one_contract_run() {
    let plan = finder_plan(Difficulty::High, runs());
    assert_eq!(count(&plan, Stage::Defect), 3);
    assert_eq!(count(&plan, Stage::Contract), 1);
}

#[test]
fn the_defect_runs_follow_the_difficulty() {
    assert_eq!(count(&finder_plan(Difficulty::Low, runs()), Stage::Defect), 1);
    assert_eq!(
        count(&finder_plan(Difficulty::Medium, runs()), Stage::Defect),
        2
    );
}

#[test]
fn the_defect_runs_do_not_see_the_report_and_the_contract_run_does() {
    for launch in finder_plan(Difficulty::High, runs()) {
        assert_eq!(launch.sees_report, launch.stage == Stage::Contract);
    }
}

#[test]
fn the_defect_runs_read_the_files_in_different_orders() {
    let plan = finder_plan(Difficulty::High, runs());
    let mut orders: Vec<FileOrder> = plan
        .iter()
        .filter(|launch| launch.stage == Stage::Defect)
        .map(|launch| launch.order)
        .collect();
    orders.dedup();
    assert_eq!(orders.len(), 3);
}

#[test]
fn defect_runs_outside_one_to_three_are_refused() {
    assert_eq!(DefectRuns::new(0, 2, 3), Err(StagesError::DefectRuns(0)));
    assert_eq!(DefectRuns::new(1, 2, 4), Err(StagesError::DefectRuns(4)));
}

fn finding(number: u32) -> Tracked {
    Tracked {
        id: FindingNumber(number),
        finding: RawFinding {
            lens: Lens::Defect,
            category: Category::Defect,
            path: "a.rs".to_owned(),
            lines: Lines::new(1, 2).unwrap(),
            title: "t".to_owned(),
            body: "b".to_owned(),
            severity: Severity::High,
            actor: Actor::NormalUse,
            effort: Effort::S,
        },
    }
}

#[test]
fn each_finding_gets_one_verifier_in_a_fresh_read_only_context() {
    let plan = verifier_plan(&[finding(1), finding(2)]);
    assert_eq!(plan.len(), 2);
    assert!(plan.iter().all(|launch| launch.stage == Stage::Verifier));
    assert!(plan.iter().all(|launch| launch.fresh && launch.read_only));
    assert_eq!(plan[1].finding, Some(FindingNumber(2)));
}

#[test]
fn a_failed_stage_makes_the_review_incomplete_never_valid() {
    let coverage = coverage(2, &[StageResult::Done, StageResult::Failed], 0);
    assert_eq!(coverage.stages_run, 2);
    assert_eq!(coverage.stages_failed, 1);
    assert_eq!(verdict(&[], &coverage, false), ReviewVerdict::Incomplete);
}

#[test]
fn an_out_of_budget_verifier_counts_as_failed() {
    let coverage = coverage(1, &[StageResult::OutOfBudget], 0);
    assert_eq!(coverage.stages_failed, 1);
    assert_eq!(verdict(&[], &coverage, false), ReviewVerdict::Incomplete);
}

#[test]
fn incomplete_is_rerun_once_then_goes_to_the_human() {
    assert_eq!(next(ReviewVerdict::Incomplete, 1), Next::Rerun);
    assert_eq!(next(ReviewVerdict::Incomplete, 2), Next::Human);
    assert_eq!(next(ReviewVerdict::Incomplete, 3), Next::Human);
}

#[test]
fn a_complete_verdict_is_final() {
    assert_eq!(
        next(ReviewVerdict::Valid, 1),
        Next::Final(ReviewVerdict::Valid)
    );
    assert_eq!(
        next(ReviewVerdict::NotValid, 2),
        Next::Final(ReviewVerdict::NotValid)
    );
}

#[test]
fn two_defect_runs_wording_one_failure_differently_are_one_block() {
    let mut first = finding(1).finding;
    let mut second = first.clone();
    first.title = "off by one".to_owned();
    second.title = "the last item is skipped".to_owned();
    second.lines = Lines::new(2, 4).unwrap();
    let merged = merge(&[], vec![first, second]).unwrap();
    assert_eq!(merged.len(), 1);
}

#[test]
fn a_launched_stage_that_never_reported_makes_the_review_incomplete() {
    let coverage = coverage(3, &[StageResult::Done], 0);
    assert_eq!(coverage.stages_failed, 2);
    assert_eq!(verdict(&[], &coverage, false), ReviewVerdict::Incomplete);
}
