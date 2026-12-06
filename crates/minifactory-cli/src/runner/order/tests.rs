use super::*;

fn machine(extra_pool_line: &str) -> Machine {
    let text = format!(
        r#"
name = "m"

[[project]]
url = "https://h/p/low"
priority = 1

[[project]]
url = "https://h/p/high"
priority = 10

[[account]]
name = "max"
provider = "anthropic"
billing = "subscription"

[[pool]]
name = "one"
kind = "local"
agent = "default"
account = "max"
models = ["opus"]
slots = 1
{extra_pool_line}
"#
    );
    Machine::parse(&text, &["default"]).unwrap()
}

#[test]
fn two_projects_of_priority_10_and_1_are_asked_100_and_10_times_over_110_claims() {
    let mut rotation = Rotation::new(&[10, 1]);
    let mut asked = [0_u32; 2];
    for _ in 0..110 {
        let project = rotation.next(|_| true).unwrap();
        asked[project] += 1;
    }
    assert_eq!(asked, [100, 10]);
}

#[test]
fn the_highest_priority_is_asked_first() {
    let mut rotation = Rotation::new(&[1, 10]);
    assert_eq!(rotation.next(|_| true), Some(1));
}

#[test]
fn a_project_without_work_is_skipped_and_none_is_returned_when_nobody_has_work() {
    let mut rotation = Rotation::new(&[10, 1]);
    for _ in 0..20 {
        assert_eq!(rotation.next(|project| project == 1), Some(1));
    }
    assert_eq!(rotation.next(|_| false), None);
}

#[test]
fn a_pool_serves_every_project_unless_a_project_names_its_pools() {
    let all = machine("");
    assert_eq!(projects_of(&all, &all.pools[0]), vec![0, 1]);
    let text = r#"
name = "m"

[[project]]
url = "https://h/p/a"
priority = 5
pools = ["other"]

[[project]]
url = "https://h/p/b"
priority = 5

[[account]]
name = "max"
provider = "anthropic"
billing = "subscription"

[[pool]]
name = "one"
kind = "local"
agent = "default"
account = "max"
models = ["opus"]
slots = 1

[[pool]]
name = "other"
kind = "local"
agent = "default"
account = "max"
models = ["opus"]
slots = 1
"#;
    let machine = Machine::parse(text, &["default"]).unwrap();
    assert_eq!(projects_of(&machine, &machine.pools[0]), vec![1]);
    assert_eq!(projects_of(&machine, &machine.pools[1]), vec![0, 1]);
}
