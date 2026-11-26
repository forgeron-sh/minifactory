// Reviewer reproduction, MIS-0027 review 2: a clean during a slow push.
#[test]
fn repro_clean_during_a_slow_push() {
    let pair = Pair::new();
    let (id, head, _folder) = saved_mission_drive_at(&pair.clone, 1, MissionState::Done);
    let content = content_ref(id);
    // Everything on the authority but the content, as after a push that raced the save.
    git(&pair.clone, &["push", "-q", "origin", "refs/minifactory/*:refs/minifactory/*", &format!("^{content}")]);
    assert_eq!(target(&pair.authority, &content), None);
    // The first push to reach the authority waits 3 s after it received its commands.
    let marker = pair.authority.join("first-push");
    let hooks = pair.authority.join("hooks");
    std::fs::create_dir_all(&hooks).unwrap();
    let script = hooks.join("pre-receive");
    std::fs::write(&script, format!("#!/bin/sh\ncat >/dev/null\nif [ ! -e {m} ]; then touch {m}; sleep 3; fi\n", m = marker.display())).unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let clone = pair.clone.clone();
    let pushing = std::thread::spawn(move || Store::open(&clone).unwrap().push("origin"));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    while !marker.exists() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(marker.exists());
    let a = Store::open(&pair.clone).unwrap();
    let cleaned = a.clean_drive(id, at(500), Some("origin"));
    let pushed = pushing.join().unwrap();
    eprintln!("REPRO-C clean: {cleaned:?}; slow push: {pushed:?}");
    eprintln!("REPRO-C here: content {:?}; authority: drive cleaned {}, content {:?} (saved head {head})",
        target(&pair.clone, &content),
        target(&pair.authority, &ref_of(id)) == target(&pair.clone, &ref_of(id)),
        target(&pair.authority, &content));
    let other = pair.second_clone();
    let fetched = Store::open(&other).unwrap().fetch("origin");
    eprintln!("REPRO-C other clone fetch: {:?}; content there {:?}", fetched.map(|f| f.dropped), target(&other, &content));
    let synced = a.sync("origin").map(|_| ());
    eprintln!("REPRO-C after sync from the cleaning clone: {synced:?}; authority content {:?}", target(&pair.authority, &content));
    assert_eq!(target(&pair.authority, &content), None, "cleaned content reached the authority");
}
