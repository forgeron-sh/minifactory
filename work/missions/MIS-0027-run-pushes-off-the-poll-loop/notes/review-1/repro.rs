
// Reviewer reproductions, MIS-0027 review.
fn slow_ssh(setup: &Setup, transport: &str) {
    setup.repo.git(&["remote", "add", "origin", "ssh://unreachable.invalid/repo.git"]);
    setup.repo.git(&["config", "core.sshCommand", transport]);
    step(&setup.repo.path, &["init", "--authority", "origin"]);
}

#[test]
fn repro_end_save_during_a_long_push() {
    let setup = sessioned();
    slow_ssh(&setup, "sleep 8; false");
    let folder = restored(&setup, "DRV-0001");
    let start = Instant::now();
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_WRITE", path(&folder.join(NOTES))), ("AGENT_PAUSE", "2"), ("AGENT_EXIT", "3")],
        &CODER,
    );
    eprintln!("REPRO-A took {:?} code {} stderr: {}", start.elapsed(), run.code, run.stderr);
    eprintln!("REPRO-A subjects: {:?}", subjects(&setup.repo.path, CONTENT));
    assert_eq!(subjects(&setup.repo.path, CONTENT), ["DRV-0001: SES-0001 at its end"]);
}

#[test]
fn repro_save_while_running_under_a_slow_push() {
    let setup = sessioned();
    slow_ssh(&setup, "sleep 3; false");
    let folder = restored(&setup, "DRV-0001");
    let saved = setup.repo.outside().join("saved");
    let run = setup.run_with(
        &setup.repo.path,
        None,
        &[("AGENT_WRITE", path(&folder.join(NOTES))), ("AGENT_SAVED", path(&saved))],
        &CODER,
    );
    let listed = std::fs::read_to_string(&saved).unwrap_or_default();
    eprintln!("REPRO-B code {} saved after 9 s: {listed:?} subjects: {:?} stderr: {}", run.code, subjects(&setup.repo.path, CONTENT), run.stderr);
    assert_eq!(listed, format!("{NOTES}\n"));
}
