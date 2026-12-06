use super::*;

fn held(version: u64, text: Option<&str>) -> Held<'_> {
    Held {
        version,
        bytes: text.map(str::as_bytes),
    }
}

fn incoming(base: Option<u64>, text: Option<&str>) -> Incoming<'_> {
    Incoming {
        base,
        bytes: text.map(str::as_bytes),
    }
}

// The line merge.

#[test]
fn two_edits_on_different_lines_merge_into_one_text() {
    let base = "one\ntwo\nthree\nfour\n";
    let ours = "ONE\ntwo\nthree\nfour\n";
    let theirs = "one\ntwo\nthree\nFOUR\n";
    assert_eq!(
        merge_lines(base, ours, theirs).as_deref(),
        Some("ONE\ntwo\nthree\nFOUR\n")
    );
}

#[test]
fn two_edits_of_the_same_line_do_not_merge() {
    assert_eq!(merge_lines("a\nb\nc\n", "a\nX\nc\n", "a\nY\nc\n"), None);
}

#[test]
fn the_same_edit_on_both_sides_is_taken_once() {
    assert_eq!(
        merge_lines("a\nb\nc\n", "a\nX\nc\n", "a\nX\nc\n").as_deref(),
        Some("a\nX\nc\n")
    );
}

#[test]
fn two_insertions_at_the_same_place_do_not_merge() {
    assert_eq!(merge_lines("a\nc\n", "a\nb\nc\n", "a\nB\nc\n"), None);
}

#[test]
fn edits_on_neighbouring_lines_do_not_merge() {
    assert_eq!(merge_lines("a\nb\nc\n", "A\nb\nc\n", "a\nB\nc\n"), None);
}

#[test]
fn an_insertion_and_a_deletion_apart_merge() {
    let base = "a\nb\nc\nd\ne\n";
    let ours = "a\nb\nc\nd\ne\nf\n";
    let theirs = "b\nc\nd\ne\n";
    assert_eq!(
        merge_lines(base, ours, theirs).as_deref(),
        Some("b\nc\nd\ne\nf\n")
    );
}

#[test]
fn a_merge_from_an_empty_base_needs_the_two_sides_to_agree() {
    assert_eq!(merge_lines("", "a\n", "b\n"), None);
    assert_eq!(merge_lines("", "a\n", "a\n").as_deref(), Some("a\n"));
}

#[test]
fn a_text_too_large_for_the_diff_is_not_merged() {
    let base: String = (0..5_000).map(|n| format!("{n}\n")).collect();
    let ours: String = (0..5_000).map(|n| format!("o{n}\n")).collect();
    let theirs: String = (0..5_000).map(|n| format!("t{n}\n")).collect();
    assert_eq!(merge_lines(&base, &ours, &theirs), None);
}

// What the server does with a change.

#[test]
fn a_change_on_an_unchanged_file_applies() {
    let held = held(7, Some("a\n"));
    assert_eq!(
        resolve(&incoming(Some(7), Some("b\n")), Some(&held), Base::Unknown),
        FileResolution::Applied
    );
}

#[test]
fn a_new_file_applies_when_the_server_has_none() {
    assert_eq!(
        resolve(&incoming(None, Some("a\n")), None, Base::Empty),
        FileResolution::Applied
    );
}

#[test]
fn a_deletion_of_an_unchanged_file_applies() {
    let held = held(7, Some("a\n"));
    assert_eq!(
        resolve(&incoming(Some(7), None), Some(&held), Base::Unknown),
        FileResolution::Applied
    );
}

#[test]
fn a_change_equal_to_what_the_server_holds_writes_nothing() {
    let held = held(9, Some("same\n"));
    assert_eq!(
        resolve(
            &incoming(Some(7), Some("same\n")),
            Some(&held),
            Base::Bytes(b"old\n")
        ),
        FileResolution::Unchanged
    );
}

#[test]
fn non_overlapping_text_changes_merge_from_the_common_version() {
    let held = held(9, Some("a\nb\nC\n"));
    let resolved = resolve(
        &incoming(Some(7), Some("A\nb\nc\n")),
        Some(&held),
        Base::Bytes(b"a\nb\nc\n"),
    );
    assert_eq!(resolved, FileResolution::Merged(b"A\nb\nC\n".to_vec()));
}

#[test]
fn overlapping_text_changes_keep_both() {
    let held = held(9, Some("a\nX\nc\n"));
    let resolved = resolve(
        &incoming(Some(7), Some("a\nY\nc\n")),
        Some(&held),
        Base::Bytes(b"a\nb\nc\n"),
    );
    assert_eq!(resolved, FileResolution::KeepBoth);
}

#[test]
fn text_changes_without_a_known_common_version_keep_both() {
    let held = held(9, Some("a\nb\nC\n"));
    let resolved = resolve(
        &incoming(Some(2), Some("A\nb\nc\n")),
        Some(&held),
        Base::Unknown,
    );
    assert_eq!(resolved, FileResolution::KeepBoth);
}

#[test]
fn a_binary_file_changed_twice_keeps_both() {
    let png = b"\x89PNG\r\n\x1a\n\x00one".as_slice();
    let other = b"\x89PNG\r\n\x1a\n\x00two".as_slice();
    let held = Held {
        version: 9,
        bytes: Some(other),
    };
    let resolved = resolve(
        &Incoming {
            base: Some(7),
            bytes: Some(png),
        },
        Some(&held),
        Base::Bytes(b"\x89PNG\r\n\x1a\n\x00zero"),
    );
    assert_eq!(resolved, FileResolution::KeepBoth);
}

#[test]
fn a_file_deleted_here_and_changed_there_keeps_the_changed_one_as_a_copy() {
    let held = held(9, None);
    let resolved = resolve(
        &incoming(Some(7), Some("edited\n")),
        Some(&held),
        Base::Bytes(b"old\n"),
    );
    assert_eq!(resolved, FileResolution::KeepBoth);
}

#[test]
fn a_file_deleted_by_the_sender_and_changed_on_the_server_stays() {
    let held = held(9, Some("edited\n"));
    let resolved = resolve(&incoming(Some(7), None), Some(&held), Base::Bytes(b"old\n"));
    assert_eq!(resolved, FileResolution::KeepServer);
}

#[test]
fn a_file_deleted_on_both_sides_writes_nothing() {
    let held = held(9, None);
    assert_eq!(
        resolve(&incoming(Some(7), None), Some(&held), Base::Unknown),
        FileResolution::Unchanged
    );
}

// The name of a conflict copy.

#[test]
fn the_copy_is_named_for_the_session_before_the_extension() {
    assert_eq!(
        conflict_path("notes/plan.md", "SES-0007", |_| false),
        "notes/plan.conflict-SES-0007.md"
    );
    assert_eq!(
        conflict_path("Makefile", "SES-0007", |_| false),
        "Makefile.conflict-SES-0007"
    );
    assert_eq!(
        conflict_path(".gitignore", "SES-0007", |_| false),
        ".gitignore.conflict-SES-0007"
    );
    assert_eq!(
        conflict_path("a.tar.gz", "SES-0007", |_| false),
        "a.tar.conflict-SES-0007.gz"
    );
}

#[test]
fn a_copy_edited_and_sent_again_is_not_a_copy_of_a_copy() {
    assert_eq!(
        conflict_path("plan.conflict-SES-0007.md", "SES-0009", |_| false),
        "plan.conflict-SES-0009.md"
    );
    assert_eq!(
        conflict_path("plan.conflict-SES-0007", "SES-0009", |_| false),
        "plan.conflict-SES-0009"
    );
    let again = conflict_path("d/plan.conflict-SES-0007.md", "SES-0009", |_| false);
    assert_eq!(again.matches(CONFLICT_MARK).count(), 1, "{again}");
}

#[test]
fn a_copy_name_already_taken_gets_a_number() {
    let taken =
        |path: &str| path == "plan.conflict-SES-0007.md" || path == "plan.conflict-SES-0007-2.md";
    assert_eq!(
        conflict_path("plan.md", "SES-0007", taken),
        "plan.conflict-SES-0007-3.md"
    );
}

#[test]
fn a_copy_of_a_copy_that_was_itself_copied_by_the_same_session_stays_single() {
    let taken = |path: &str| path == "plan.conflict-SES-0007.md";
    let name = conflict_path("plan.conflict-SES-0007.md", "SES-0007", taken);
    assert_eq!(name, "plan.conflict-SES-0007-2.md");
    assert_eq!(name.matches(CONFLICT_MARK).count(), 1);
}
