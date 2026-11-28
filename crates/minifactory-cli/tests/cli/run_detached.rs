//! MIS-0053 milestone 4: `run --timeout` stops a descendant of the session that left its
//! process group (DEC-0036), and its help says where. Through an agent script of its own.

#[cfg(target_os = "linux")]
use std::time::{Duration, Instant};

use crate::run::Setup;
#[cfg(target_os = "linux")]
use crate::run::{CODER, PROMPT};

/// The pid and the start time (field 22 of `/proc/<pid>/stat`) of a process, which name
/// it for good where a pid alone can be reused; `None` when it has no entry.
#[cfg(target_os = "linux")]
fn identity(pid: &str) -> Option<(String, char, String)> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let fields: Vec<&str> = stat.rsplit_once(')')?.1.split_whitespace().collect();
    Some((
        pid.to_owned(),
        fields.first()?.chars().next()?,
        fields.get(19)?.to_string(),
    ))
}

#[cfg(target_os = "linux")]
#[test]
fn the_timeout_stops_a_descendant_that_left_the_group() {
    let setup = Setup::new();
    let outside = setup.repo.outside();
    let record = outside.join("detached");
    let detached = outside.join("detached.sh");
    // The pid and start time are written before the agent goes on; the stdio of the
    // detached process is off the pipes `run`'s caller reads, so a leftover cannot hang it.
    std::fs::write(
        &detached,
        format!(
            "echo $$ $(sed 's/.*) //' /proc/$$/stat | cut -d' ' -f20) > {}\nexec sleep 300\n",
            record.display()
        ),
    )
    .unwrap();
    let agent = outside.join("detaching-agent.sh");
    std::fs::write(
        &agent,
        format!(
            "setsid sh {} </dev/null >/dev/null 2>&1 &\nwhile [ ! -s {} ]; do sleep 0.05; done\nsleep 300\n",
            detached.display(),
            record.display()
        ),
    )
    .unwrap();
    setup.config(&format!(
        "command = [\"/bin/sh\", {:?}]\nprompt = {PROMPT:?}\n",
        agent.to_str().unwrap()
    ));

    let mut args = CODER.to_vec();
    args.extend(["--timeout", "1"]);
    let run = setup.run_with(&setup.repo.path, None, &[], &args);

    assert_ne!(run.code, 0);
    let line = run.stderr.trim_end();
    assert_eq!(line.lines().count(), 1, "{line}");
    assert!(line.contains("timed out after 1 second"), "{line}");
    let text = std::fs::read_to_string(&record).unwrap();
    let mut words = text.split_whitespace();
    let pid = words.next().unwrap();
    let start = words.next().unwrap();
    // `run` has exited: the system reaps what it left, so an ended process counts as gone.
    let until = Instant::now() + Duration::from_secs(5);
    let left = loop {
        let left =
            identity(pid).filter(|(_, state, began)| began == start && !matches!(state, 'Z' | 'X'));
        if left.is_none() || Instant::now() >= until {
            break left;
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(
        left.is_none(),
        "the detached process {pid} is left: {left:?}"
    );
}

#[test]
fn the_help_of_the_timeout_says_where_a_detached_descendant_outlives_it() {
    let setup = Setup::new();
    let help = setup.run(&["run", "--help"]);
    assert_eq!(help.code, 0, "{}", help.stderr);
    assert!(help.stdout.contains("macOS"), "{}", help.stdout);
    assert!(help.stdout.contains("Windows"), "{}", help.stdout);
}
