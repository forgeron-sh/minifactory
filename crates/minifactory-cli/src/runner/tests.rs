use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use super::*;
use crate::machine::Machine;

const AGENTS: [&str; 1] = ["default"];

fn machine(account_slots: &str, pool_slots: u32) -> Machine {
    let text = format!(
        r#"
name = "m"

[[project]]
url = "https://h/p/a"
priority = 1

[[account]]
name = "max"
provider = "anthropic"
billing = "subscription"
{account_slots}

[[pool]]
name = "one"
kind = "local"
agent = "default"
account = "max"
models = ["opus"]
slots = {pool_slots}

[[pool]]
name = "two"
kind = "local"
agent = "default"
account = "max"
models = ["opus"]
slots = {pool_slots}
"#
    );
    Machine::parse(&text, &AGENTS).unwrap()
}

/// A fake agent: holds its slot for a moment and records how many ran together.
fn run_fake_sessions(slots: &Slots, pools: &[&str], sessions_each: u32) -> u32 {
    let running = AtomicU32::new(0);
    let most = AtomicU32::new(0);
    std::thread::scope(|scope| {
        for pool in pools {
            for _ in 0..sessions_each {
                let (running, most) = (&running, &most);
                scope.spawn(move || {
                    let permit = loop {
                        match slots.try_acquire(pool) {
                            Ok(permit) => break permit,
                            Err(_) => std::thread::sleep(Duration::from_millis(1)),
                        }
                    };
                    let now = running.fetch_add(1, Ordering::SeqCst) + 1;
                    most.fetch_max(now, Ordering::SeqCst);
                    std::thread::sleep(Duration::from_millis(15));
                    running.fetch_sub(1, Ordering::SeqCst);
                    drop(permit);
                });
            }
        }
    });
    most.load(Ordering::SeqCst)
}

#[test]
fn two_pools_on_one_account_never_run_more_sessions_than_the_account_slots() {
    let slots = Slots::from_machine(&machine("slots = 4", 3));
    let most = run_fake_sessions(&slots, &["one", "two"], 6);
    assert!(
        most <= 4,
        "{most} sessions ran together on a 4 slot account"
    );
    assert!(most >= 2, "the fake sessions never overlapped: {most}");
    assert_eq!(slots.used("max"), 0, "every slot is given back");
}

#[test]
fn a_pool_never_passes_its_own_slots_either() {
    let slots = Slots::from_machine(&machine("slots = 4", 1));
    let most = run_fake_sessions(&slots, &["one"], 5);
    assert_eq!(most, 1);
}

#[test]
fn a_full_account_refuses_with_the_reason_and_a_freed_slot_is_taken_again() {
    let slots = Slots::from_machine(&machine("slots = 2", 2));
    let first = slots.try_acquire("one").unwrap();
    let _second = slots.try_acquire("two").unwrap();
    assert_eq!(slots.used("max"), 2);
    let refused = slots.try_acquire("one").unwrap_err();
    assert_eq!(refused, Full::Account("max".to_owned()));
    assert!(!refused.to_string().contains('\n'));
    drop(first);
    assert!(slots.try_acquire("one").is_ok());
}

#[test]
fn an_account_without_slots_is_bounded_by_its_pools_only() {
    let slots = Slots::from_machine(&machine("", 1));
    let _a = slots.try_acquire("one").unwrap();
    let _b = slots.try_acquire("two").unwrap();
    assert_eq!(
        slots.try_acquire("one").unwrap_err(),
        Full::Pool("one".to_owned())
    );
}

#[test]
fn a_pool_that_does_not_exist_is_refused() {
    let slots = Slots::from_machine(&machine("slots = 2", 1));
    assert_eq!(
        slots.try_acquire("three").unwrap_err(),
        Full::Unknown("three".to_owned())
    );
}
