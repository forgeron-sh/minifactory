use super::*;

fn at(start: Instant, millis: u64) -> Instant {
    start + Duration::from_millis(millis)
}

fn entry(path: &str, size: u64, modified: u64) -> Entry {
    Entry {
        path: PathBuf::from(path),
        size,
        modified: Some(SystemTime::UNIX_EPOCH + Duration::from_secs(modified)),
    }
}

fn listing(entries: &[Entry]) -> Listing {
    Some(entries.to_vec())
}

/// Each instant, from `from` to `to` in steps of `step` milliseconds, at which the
/// watch, given `listings` at their instants, becomes due: the save points a caller
/// that saves when due would make.
fn due_points(
    watch: &mut Watch,
    start: Instant,
    listings: &[(u64, Listing)],
    to: u64,
    step: u64,
) -> Vec<u64> {
    let mut points = Vec::new();
    let mut millis = 0;
    while millis <= to {
        for (when, seen) in listings {
            if *when == millis {
                watch.observe(seen.clone(), at(start, millis));
            }
        }
        if watch.due(at(start, millis)) {
            points.push(millis);
            watch.attempted();
        }
        millis += step;
    }
    points
}

#[test]
fn the_intervals_are_two_and_five_seconds() {
    assert_eq!(SCAN, Duration::from_secs(2));
    assert_eq!(QUIET, Duration::from_secs(5));
}

#[test]
fn a_scan_is_due_every_two_seconds() {
    let start = Instant::now();
    assert!(!scan_due(start, start));
    assert!(!scan_due(start, at(start, 1_900)));
    assert!(scan_due(start, at(start, 2_000)));
    assert!(scan_due(start, at(start, 3_000)));
}

#[test]
fn a_folder_that_never_changes_is_never_due() {
    let start = Instant::now();
    for same in [None, listing(&[]), listing(&[entry("a.md", 3, 10)])] {
        let mut watch = Watch::new(same.clone());
        let seen: Vec<(u64, Listing)> = (0..30).map(|n| (n * 2_000, same.clone())).collect();
        assert_eq!(
            due_points(&mut watch, start, &seen, 60_000, 500),
            Vec::<u64>::new(),
            "{same:?}"
        );
        assert!(!changed(&same, &same), "{same:?}");
    }
    assert!(!save_due(None, at(start, 60_000)));
}

#[test]
fn one_change_is_due_five_seconds_after_it_and_not_before() {
    let start = Instant::now();
    let mut watch = Watch::new(listing(&[]));
    assert!(watch.observe(listing(&[entry("a.md", 3, 10)]), at(start, 1_000)));
    assert!(!watch.due(at(start, 1_000)));
    assert!(!watch.due(at(start, 5_900)));
    assert!(watch.due(at(start, 6_000)));
    assert!(watch.due(at(start, 8_000)));
    assert!(!save_due(Some(start), at(start, 4_999)));
    assert!(save_due(Some(start), at(start, 5_000)));
}

#[test]
fn a_burst_of_changes_gives_one_due_point_after_the_last() {
    let start = Instant::now();
    let mut watch = Watch::new(listing(&[]));
    let seen = [
        (1_000, listing(&[entry("a.md", 1, 10)])),
        (2_000, listing(&[entry("a.md", 2, 11)])),
        (3_000, listing(&[entry("a.md", 3, 12)])),
    ];
    // Checked every half second, the burst ending at 3 s: one save, at 8 s.
    assert_eq!(due_points(&mut watch, start, &seen, 15_000, 500), [8_000]);
}

#[test]
fn a_folder_appearing_or_disappearing_is_a_change() {
    let one = listing(&[entry("a.md", 3, 10)]);
    assert!(changed(&None, &listing(&[])));
    assert!(changed(&None, &one));
    assert!(changed(&one, &None));
    assert!(changed(&listing(&[]), &None));
    let start = Instant::now();
    for (before, after) in [(None, one.clone()), (one.clone(), None)] {
        let mut watch = Watch::new(before.clone());
        assert!(watch.observe(after.clone(), start), "{before:?} {after:?}");
        assert!(watch.due(at(start, 5_000)), "{before:?} {after:?}");
    }
}

#[test]
fn a_change_of_size_or_of_modification_time_is_a_change() {
    let before = listing(&[entry("a.md", 3, 10)]);
    assert!(changed(&before, &listing(&[entry("a.md", 4, 10)])));
    assert!(changed(&before, &listing(&[entry("a.md", 3, 11)])));
    assert!(changed(&before, &listing(&[entry("b.md", 3, 10)])));
    assert!(changed(
        &before,
        &listing(&[entry("a.md", 3, 10), entry("b.md", 3, 10)])
    ));
    assert!(!changed(&before, &listing(&[entry("a.md", 3, 10)])));
}

#[test]
fn after_a_save_nothing_is_due_until_the_next_change() {
    let start = Instant::now();
    let first = listing(&[entry("a.md", 3, 10)]);
    let second = listing(&[entry("a.md", 4, 20)]);
    let mut watch = Watch::new(listing(&[]));
    let mut seen: Vec<(u64, Listing)> = vec![(0, first.clone())];
    // Unchanged for a minute after its save, then changed once more at 70 s.
    seen.extend((1..=34).map(|n| (n * 2_000, first.clone())));
    seen.push((70_000, second.clone()));
    seen.extend((36..=45).map(|n| (n * 2_000, second.clone())));
    assert_eq!(
        due_points(&mut watch, start, &seen, 90_000, 500),
        [5_000, 75_000]
    );
}

#[test]
fn a_refused_save_is_not_retried_without_a_change() {
    let start = Instant::now();
    let mut watch = Watch::new(None);
    assert!(watch.observe(listing(&[entry(".env", 8, 10)]), start));
    assert!(watch.due(at(start, 5_000)));
    // The save was refused: the attempt is recorded the same way.
    watch.attempted();
    for n in 3..=30 {
        assert!(!watch.observe(listing(&[entry(".env", 8, 10)]), at(start, n * 2_000)));
        assert!(!watch.due(at(start, n * 2_000)), "{n}");
    }
    // A new change makes it due again.
    assert!(watch.observe(listing(&[entry(".env", 9, 70)]), at(start, 62_000)));
    assert!(watch.due(at(start, 67_000)));
}

fn tempdir() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn paths(listing: &Listing) -> Vec<String> {
    listing
        .as_ref()
        .unwrap()
        .iter()
        .map(|entry| entry.path.to_string_lossy().replace('\\', "/"))
        .collect()
}

#[test]
fn an_absent_folder_lists_as_none() {
    let dir = tempdir();
    assert_eq!(list(&dir.path().join("absent")).unwrap(), None);
    assert_eq!(list(dir.path()).unwrap(), Some(Vec::new()));
}

#[cfg(unix)]
#[test]
fn the_listing_is_recursive_and_does_not_descend_into_a_link() {
    let dir = tempdir();
    let folder = dir.path().join("drive");
    let outside = dir.path().join("outside");
    std::fs::create_dir_all(folder.join("milestones/MIL-0001")).unwrap();
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(folder.join("milestones/MIL-0001/notes.md"), "four").unwrap();
    std::fs::write(folder.join("top.md"), "x").unwrap();
    std::fs::write(outside.join("far.md"), "far").unwrap();
    std::os::unix::fs::symlink(&outside, folder.join("link")).unwrap();
    let listed = list(&folder).unwrap();
    assert_eq!(
        paths(&listed),
        ["link", "milestones/MIL-0001/notes.md", "top.md"]
    );
    let nested = &listed.as_ref().unwrap()[1];
    assert_eq!(nested.size, 4);
    assert!(nested.modified.is_some());
}

#[test]
fn the_listing_sees_a_change_of_size_and_of_modification_time() {
    let dir = tempdir();
    let file = dir.path().join("a.md");
    std::fs::write(&file, "one").unwrap();
    let first = list(dir.path()).unwrap();
    // Same size, another modification time.
    std::fs::write(&file, "two").unwrap();
    std::fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000))
        .unwrap();
    let second = list(dir.path()).unwrap();
    assert_eq!(
        first.as_ref().unwrap()[0].size,
        second.as_ref().unwrap()[0].size
    );
    assert!(changed(&first, &second));
    // Another size, the same modification time.
    std::fs::write(&file, "three").unwrap();
    std::fs::File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1_000))
        .unwrap();
    let third = list(dir.path()).unwrap();
    assert_eq!(
        second.as_ref().unwrap()[0].modified,
        third.as_ref().unwrap()[0].modified
    );
    assert!(changed(&second, &third));
}
