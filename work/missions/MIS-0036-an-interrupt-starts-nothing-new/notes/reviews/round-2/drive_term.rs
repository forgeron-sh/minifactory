
/// Reviewer's scratch (not committed): fix brief 1, item 1.1, with a drive and a slow
/// authority. A TERM after the agent exited, during the end save's push wait.
#[test]
#[ignore]
fn review_term_after_exit_keeps_the_end_save() {
    use std::os::unix::fs::PermissionsExt;
    let mut bad = Vec::new();
    for round in 0..5 {
        let setup = sessioned();
        let log = logged_authority(&setup);
        let folder = restored(&setup, "DRV-0001");
        // Slow every push from now on.
        let hooks = [setup.repo.outside().join("authority.git").join("hooks").join("pre-receive")];
        let body = std::fs::read_to_string(&hooks[0]).unwrap().replace("#!/bin/sh\n", "#!/bin/sh\nsleep 2\n");
        std::fs::write(&hooks[0], body).unwrap();
        std::fs::set_permissions(&hooks[0], std::fs::Permissions::from_mode(0o755)).unwrap();
        let child = Command::new(assert_cmd::cargo::cargo_bin("minifactory"))
            .current_dir(&setup.repo.path)
            .env_remove("MINIFACTORY_ROLE")
            .env_remove("MINIFACTORY_SESSION")
            .envs(setup.config_env())
            .env("AGENT_WRITE", folder.join(NOTES))
            .env("AGENT_MARK", &setup.mark)
            .env("AGENT_EXIT", "5")
            .args(CODER)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        wait_for(&setup.mark);
        std::thread::sleep(Duration::from_millis(500));
        assert!(Command::new("kill").args(["-TERM", &child.id().to_string()]).status().unwrap().success());
        let output = child.wait_with_output().unwrap();
        let subj = subjects(&setup.repo.path, CONTENT);
        let end = sessions(&setup).first().and_then(end_of);
        let pushes = std::fs::read_to_string(&log).unwrap_or_default();
        eprintln!("RD {round} code={:?} subjects={subj:?} end={end:?} stdout={:?} stderr={:?} pushes={}", output.status.code(), String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr), pushes.matches("--").count());
        if output.status.code() != Some(5) || subj != ["DRV-0001: SES-0001 at its end"] || end != Some(Ending::Exited { code: 5 }) {
            bad.push(round);
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
