use super::*;

const CI: &str = include_str!("../../../../.github/workflows/ci.yml");
const FAN_IN: &str = include_str!("fixtures/fan-in.yml");
const MATRIX: &str = include_str!("fixtures/matrix.yml");

fn graph(text: &str) -> Graph {
    parse(text).unwrap().layout().unwrap()
}

fn labels(graph: &Graph) -> Vec<Vec<&str>> {
    graph
        .stages
        .iter()
        .map(|stage| stage.iter().map(|node| node.label.as_str()).collect())
        .collect()
}

fn place(graph: &Graph, label: &str) -> Place {
    graph.find(label).unwrap().0
}

fn node<'a>(graph: &'a Graph, label: &str) -> &'a Node {
    graph.find(label).unwrap().1
}

/// The lines as pairs of labels, in the graph's order.
fn lines(graph: &Graph) -> Vec<(&str, &str)> {
    graph
        .lines
        .iter()
        .map(|line| {
            (
                graph.node(line.from).unwrap().label.as_str(),
                graph.node(line.to).unwrap().label.as_str(),
            )
        })
        .collect()
}

#[test]
fn this_repository_ci_is_one_stage_of_one_job() {
    let graph = graph(CI);
    assert_eq!(labels(&graph), vec![vec!["check"]]);
    assert!(graph.lines.is_empty());
    let check = node(&graph, "check");
    assert_eq!(check.job, "check");
    assert_eq!(check.condition, None);
    assert!(!check.greyed);
}

#[test]
fn fan_in_lays_out_three_stages_from_needs() {
    let graph = graph(FAN_IN);
    assert_eq!(
        labels(&graph),
        vec![
            vec!["a", "b", "never"],
            vec![
                "test (ubuntu-latest)",
                "test (macos-latest)",
                "test (windows-latest)",
                "after-never",
            ],
            vec!["publish"],
        ]
    );
    assert_eq!(place(&graph, "a"), Place { stage: 0, row: 0 });
    assert_eq!(
        place(&graph, "test (macos-latest)"),
        Place { stage: 1, row: 1 }
    );
    assert_eq!(place(&graph, "publish"), Place { stage: 2, row: 0 });
}

#[test]
fn fan_in_draws_a_line_from_each_need_to_each_matrix_value() {
    let graph = graph(FAN_IN);
    assert_eq!(
        lines(&graph),
        vec![
            ("a", "test (ubuntu-latest)"),
            ("b", "test (ubuntu-latest)"),
            ("a", "test (macos-latest)"),
            ("b", "test (macos-latest)"),
            ("a", "test (windows-latest)"),
            ("b", "test (windows-latest)"),
            ("never", "after-never"),
            ("test (ubuntu-latest)", "publish"),
            ("test (macos-latest)", "publish"),
            ("test (windows-latest)", "publish"),
        ]
    );
}

#[test]
fn fan_in_keeps_the_matrix_values_of_each_instance() {
    let graph = graph(FAN_IN);
    let test = node(&graph, "test (windows-latest)");
    assert_eq!(test.job, "test");
    assert_eq!(
        test.values,
        vec![("os".to_owned(), "windows-latest".to_owned())]
    );
    assert_eq!(test.unexpanded, None);
}

#[test]
fn a_job_under_if_false_is_greyed_and_so_is_what_needs_it() {
    let graph = graph(FAN_IN);
    let never = node(&graph, "never");
    assert_eq!(never.condition.as_deref(), Some("false"));
    assert!(never.greyed);
    let after = node(&graph, "after-never");
    assert_eq!(after.condition, None);
    assert!(after.greyed);
    assert!(!node(&graph, "publish").greyed);
}

#[test]
fn a_matrix_applies_exclude_then_include() {
    let graph = graph(MATRIX);
    let tests: Vec<&str> = graph
        .stages
        .iter()
        .flatten()
        .filter(|node| node.job == "test")
        .map(|node| node.label.as_str())
        .collect();
    assert_eq!(
        tests,
        vec![
            "test stable on linux",
            "test stable on mac",
            "test 1.80 on linux",
            "test 1.80 on mac",
            "test nightly on linux",
            "test beta on linux",
        ]
    );
    // An include that overwrites no original value extends the combinations it matches.
    assert_eq!(
        node(&graph, "test stable on mac").values,
        vec![
            ("toolchain".to_owned(), "stable".to_owned()),
            ("os".to_owned(), "mac".to_owned()),
            ("experimental".to_owned(), "false".to_owned()),
        ]
    );
    assert_eq!(node(&graph, "test 1.80 on mac").values.len(), 2);
}

#[test]
fn a_matrix_of_numbers_names_its_values_after_the_job() {
    let graph = graph(MATRIX);
    assert!(graph.find("lint (1)").is_some());
    assert!(graph.find("lint (2)").is_some());
}

#[test]
fn a_job_name_replaces_its_id_in_the_label() {
    let graph = graph(MATRIX);
    let build = node(&graph, "Build");
    assert_eq!(build.job, "build");
    assert_eq!(place(&graph, "Build"), Place { stage: 0, row: 0 });
}

#[test]
fn a_condition_written_as_an_expression_is_kept_and_greys_when_false() {
    let graph = graph(MATRIX);
    let docs = node(&graph, "docs");
    assert_eq!(docs.condition.as_deref(), Some("${{ false }}"));
    assert!(docs.greyed);
}

#[test]
fn a_job_that_runs_always_is_not_greyed_by_a_greyed_need() {
    let graph = graph(MATRIX);
    let report = node(&graph, "report");
    assert_eq!(report.condition.as_deref(), Some("always()"));
    assert!(!report.greyed);
    assert_eq!(place(&graph, "report"), Place { stage: 2, row: 0 });
    let into_report: Vec<&str> = lines(&graph)
        .into_iter()
        .filter(|(_, to)| *to == "report")
        .map(|(from, _)| from)
        .collect();
    assert_eq!(into_report.len(), 7);
    assert_eq!(into_report.first(), Some(&"docs"));
}

#[test]
fn a_matrix_from_an_expression_stays_one_job() {
    let graph = graph(MATRIX);
    let dynamic = node(&graph, "dynamic");
    assert_eq!(
        dynamic.unexpanded.as_deref(),
        Some("${{ fromJSON(needs.build.outputs.list) }}")
    );
    assert!(dynamic.values.is_empty());
}

#[test]
fn an_unknown_need_is_refused() {
    let text = "jobs:\n  a:\n    needs: ghost\n    steps: []\n";
    assert_eq!(
        parse(text).unwrap().layout(),
        Err(WorkflowError::UnknownNeed {
            job: "a".to_owned(),
            need: "ghost".to_owned(),
        })
    );
}

#[test]
fn a_cycle_of_needs_is_refused() {
    let text = "jobs:\n  a:\n    needs: b\n  b:\n    needs: a\n";
    assert!(matches!(
        parse(text).unwrap().layout(),
        Err(WorkflowError::Cycle { .. })
    ));
}

#[test]
fn a_text_without_jobs_is_not_a_workflow() {
    assert_eq!(parse("name: x\n"), Err(WorkflowError::NoJobs));
    assert!(matches!(parse("jobs: [a"), Err(WorkflowError::Yaml { .. })));
}

#[test]
fn needs_of_the_wrong_kind_are_refused() {
    let text = "jobs:\n  a:\n    needs: {b: c}\n";
    assert_eq!(
        parse(text),
        Err(WorkflowError::Field {
            job: "a".to_owned(),
            field: "needs",
        })
    );
}

fn values_of(graph: &Graph, job: &str) -> Vec<Vec<(String, String)>> {
    graph
        .stages
        .iter()
        .flatten()
        .filter(|node| node.job == job)
        .map(|node| node.values.clone())
        .collect()
}

fn pair(name: &str, value: &str) -> (String, String) {
    (name.to_owned(), value.to_owned())
}

#[test]
fn a_matrix_of_includes_only_runs_each_entry() {
    let text = "jobs:\n  a:\n    strategy:\n      matrix:\n        include:\n          - os: linux\n          - os: mac\n";
    let graph = graph(text);
    assert_eq!(
        values_of(&graph, "a"),
        vec![vec![pair("os", "linux")], vec![pair("os", "mac")]]
    );
}

#[test]
fn an_include_never_extends_what_an_earlier_include_added() {
    // GitHub's own example: banana stands alone, then banana with a cat stands alone too.
    let text = "jobs:\n  a:\n    strategy:\n      matrix:\n        fruit: [apple]\n        include:\n          - fruit: banana\n          - fruit: banana\n            animal: cat\n";
    let graph = graph(text);
    assert_eq!(
        values_of(&graph, "a"),
        vec![
            vec![pair("fruit", "apple")],
            vec![pair("fruit", "banana")],
            vec![pair("fruit", "banana"), pair("animal", "cat")],
        ]
    );
}

#[test]
fn an_include_from_an_expression_leaves_the_matrix_to_the_run() {
    let text = "jobs:\n  a:\n    strategy:\n      matrix:\n        os: [linux]\n        include: ${{ fromJSON(inputs.more) }}\n";
    let graph = graph(text);
    let a = node(&graph, "a");
    assert_eq!(
        a.unexpanded.as_deref(),
        Some("${{ fromJSON(inputs.more) }}")
    );
}

#[test]
fn a_need_written_twice_draws_one_line() {
    let text = "jobs:\n  a:\n    steps: []\n  b:\n    needs: [a, a]\n";
    assert_eq!(graph(text).lines.len(), 1);
}

#[test]
fn a_job_key_that_is_not_a_name_is_refused_with_it() {
    assert_eq!(
        parse("jobs:\n  [a]: {}\n"),
        Err(WorkflowError::Field {
            job: "[a]".to_owned(),
            field: "jobs",
        })
    );
}
