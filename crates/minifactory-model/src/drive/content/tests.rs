use super::*;
use crate::drive::{Drive, Layout, Readers, Scope};
use crate::id::{DriveId, MissionId};
use crate::progress::MAX_MERGE_ROUNDS;
use crate::role::{HumanForm, Role};

fn text(path: &str, size: u64) -> DriveEntry {
    DriveEntry {
        path: path.to_owned(),
        size,
        kind: EntryKind::Text,
    }
}

fn mission_drive() -> Drive {
    Drive::for_mission(DriveId::new(1), MissionId::new(1))
}

// Paths.

#[test]
fn a_relative_path_without_dot_dot_or_an_empty_segment_is_valid() {
    for path in [
        "notes.md",
        "a/b/c.txt",
        ".hidden",
        "a.b/..c",
        "milestones/MIL-0001/notes.md",
    ] {
        assert_eq!(check_path(path), Ok(()), "{path}");
    }
}

#[test]
fn an_absolute_path_dot_dot_and_empty_segments_are_refused() {
    let cases = [
        ("", PathIssue::Empty),
        ("/etc/passwd", PathIssue::Absolute),
        ("..", PathIssue::Parent),
        ("../outside", PathIssue::Parent),
        ("a/../../outside", PathIssue::Parent),
        ("a/..", PathIssue::Parent),
        ("a//b", PathIssue::EmptySegment),
        ("a/", PathIssue::EmptySegment),
        ("./a", PathIssue::CurrentDir),
        ("a/./b", PathIssue::CurrentDir),
    ];
    for (path, issue) in cases {
        assert_eq!(check_path(path), Err(issue), "{path:?}");
    }
}

// The layout.

#[test]
fn the_imposed_layout_allows_the_three_folders_of_the_mission_drive() {
    for path in [
        "milestones/MIL-0001/notes.md",
        "milestones/MIL-0042/attempts/1.md",
        "fixes/1/notes.md",
        "fixes/3/deep/er.md",
        "findings/fragile-module.md",
        "findings/a/b.md",
    ] {
        assert_eq!(Layout::Imposed.allows(path), Ok(()), "{path}");
    }
}

#[test]
fn the_imposed_layout_refuses_every_other_path_naming_the_allowed_ones() {
    for path in [
        "notes.md",
        "milestones/notes.md",
        "milestones/MIL-0001",
        "milestones/MIL-1/notes.md",
        "milestones/FIX-0001/notes.md",
        "fixes/notes.md",
        "fixes/0/notes.md",
        "fixes/4/notes.md",
        "fixes/01/notes.md",
        "fixes/one/notes.md",
        "fixes/1",
        "findings",
        "Findings/a.md",
        "other/findings/a.md",
    ] {
        let issue = Layout::Imposed.allows(path).unwrap_err();
        assert_eq!(
            issue,
            ContentIssue::OutsideLayout {
                path: path.to_owned()
            },
            "{path}"
        );
        let line = issue.to_string();
        assert!(line.contains(path), "{line}");
        for allowed in IMPOSED_FOLDERS {
            assert!(line.contains(allowed), "{line}");
        }
        assert_eq!(line.lines().count(), 1, "{line}");
    }
}

#[test]
fn both_layouts_refuse_an_invalid_path_before_the_layout() {
    for layout in [Layout::Imposed, Layout::Free] {
        assert_eq!(
            layout.allows("findings/../../etc/passwd"),
            Err(ContentIssue::BadPath {
                path: "findings/../../etc/passwd".to_owned(),
                issue: PathIssue::Parent,
            }),
            "{layout}"
        );
        assert_eq!(
            layout.allows("/findings/a.md"),
            Err(ContentIssue::BadPath {
                path: "/findings/a.md".to_owned(),
                issue: PathIssue::Absolute,
            }),
            "{layout}"
        );
    }
}

#[test]
fn the_free_layout_allows_every_valid_path() {
    for path in ["notes.md", "a/b/c.txt", "milestones/notes.md", "fixes/9/x"] {
        assert_eq!(Layout::Free.allows(path), Ok(()), "{path}");
    }
}

// Text.

#[test]
fn only_valid_utf8_without_a_nul_byte_is_text() {
    assert_eq!(EntryKind::of_bytes(b""), EntryKind::Text);
    assert_eq!(EntryKind::of_bytes("é\n".as_bytes()), EntryKind::Text);
    assert_eq!(EntryKind::of_bytes(b"a\0b"), EntryKind::NulByte);
    assert_eq!(EntryKind::of_bytes(b"\0"), EntryKind::NulByte);
    assert_eq!(EntryKind::of_bytes(b"\xff\xfe"), EntryKind::NotUtf8);
}

#[test]
fn a_file_entry_carries_its_size_and_kind() {
    let entry = DriveEntry::file("a.md", b"hello\n");
    assert_eq!(entry, text("a.md", 6));
    let entry = DriveEntry::file("b.bin", b"\0\0");
    assert_eq!(entry.size, 2);
    assert_eq!(entry.kind, EntryKind::NulByte);
}

// The limits, each at its edge.

#[test]
fn the_default_limits_are_two_mebibytes_and_two_hundred_files() {
    let limits = DriveLimits::default();
    assert_eq!(limits.max_bytes, 2 * 1024 * 1024);
    assert_eq!(limits.max_files, 200);
}

#[test]
fn exactly_two_mebibytes_is_allowed_and_one_byte_more_is_refused() {
    let limits = DriveLimits::default();
    let half = 1024 * 1024;
    assert_eq!(limits.check(&[text("a", half), text("b", half)]), []);
    assert_eq!(
        limits.check(&[text("a", half), text("b", half + 1)]),
        [ContentIssue::TooLarge {
            bytes: 2 * half + 1,
            max: 2 * half,
        }]
    );
    let line = limits
        .check(&[text("a", 2 * half + 1)])
        .first()
        .unwrap()
        .to_string();
    assert!(
        line.contains("2097153") && line.contains("2097152"),
        "{line}"
    );
}

#[test]
fn two_hundred_files_are_allowed_and_one_more_is_refused() {
    let limits = DriveLimits::default();
    let files: Vec<DriveEntry> = (0..200).map(|n| text(&format!("f{n}"), 1)).collect();
    assert_eq!(limits.check(&files), []);
    let mut more = files;
    more.push(text("f200", 1));
    assert_eq!(
        limits.check(&more),
        [ContentIssue::TooManyFiles {
            files: 201,
            max: 200,
        }]
    );
}

#[test]
fn a_symbolic_link_is_refused_naming_it() {
    let issues = DriveLimits::default().check(&[
        text("a.md", 1),
        DriveEntry {
            path: "link".to_owned(),
            size: 0,
            kind: EntryKind::Symlink,
        },
    ]);
    assert_eq!(
        issues,
        [ContentIssue::Symlink {
            path: "link".to_owned()
        }]
    );
    assert!(issues.first().unwrap().to_string().contains("link"));
}

#[test]
fn a_nul_byte_or_invalid_utf8_is_refused_naming_the_file() {
    let issues = DriveLimits::default().check(&[
        DriveEntry::file("one.bin", b"a\0"),
        DriveEntry::file("two.bin", b"\xff"),
        DriveEntry::file("fine.md", b"fine"),
    ]);
    assert_eq!(
        issues,
        [
            ContentIssue::NulByte {
                path: "one.bin".to_owned()
            },
            ContentIssue::NotUtf8 {
                path: "two.bin".to_owned()
            },
        ]
    );
    for (issue, name) in issues.iter().zip(["one.bin", "two.bin"]) {
        assert!(issue.to_string().contains(name), "{issue}");
    }
}

#[test]
fn a_file_that_is_neither_a_file_nor_a_link_is_refused() {
    assert_eq!(
        DriveLimits::default().check(&[DriveEntry {
            path: "fifo".to_owned(),
            size: 0,
            kind: EntryKind::NotAFile,
        }]),
        [ContentIssue::NotAFile {
            path: "fifo".to_owned()
        }]
    );
}

#[test]
fn a_file_named_like_a_secret_is_refused_naming_it() {
    for path in [
        ".env",
        ".env.local",
        "findings/.env",
        "server.pem",
        "deploy.key",
        "id_rsa",
        "id_rsa.pub",
        "keys/ID_RSA",
        ".ENV",
    ] {
        let issues = DriveLimits::default().check(&[text(path, 1)]);
        assert_eq!(
            issues,
            [ContentIssue::Secret {
                path: path.to_owned()
            }],
            "{path}"
        );
        assert!(issues.first().unwrap().to_string().contains(path));
    }
    for path in [
        "env.md",
        "environment.md",
        "keys.md",
        "pem/notes.md",
        "rsa.md",
    ] {
        assert_eq!(DriveLimits::default().check(&[text(path, 1)]), [], "{path}");
    }
}

#[test]
fn a_secret_name_is_refused_at_every_depth() {
    for path in [
        "findings/.env/notes.md",
        "findings/id_ed25519",
        "a/b.p12/c.md",
        "cert.pfx",
        "findings/id_ecdsa_sk",
        "id_dsa",
        "X.PEM",
        "a/Id_Rsa/b.md",
        "a/keys.KEY/b.md",
    ] {
        assert_eq!(
            DriveLimits::default().check(&[text(path, 1)]),
            [ContentIssue::Secret {
                path: path.to_owned()
            }],
            "{path}"
        );
    }
    for path in ["id.md", "a/pem/notes.md", "ed25519.md", "p12.md"] {
        assert_eq!(DriveLimits::default().check(&[text(path, 1)]), [], "{path}");
    }
}

#[test]
fn nothing_under_git_is_allowed() {
    for path in [".git/config", "a/.git/HEAD", ".GIT/x"] {
        assert_eq!(
            DriveLimits::default().check(&[text(path, 1)]),
            [ContentIssue::GitDir {
                path: path.to_owned()
            }],
            "{path}"
        );
    }
    assert_eq!(DriveLimits::default().check(&[text(".gitignore", 1)]), []);
}

#[test]
fn every_issue_is_returned_in_entry_order_then_the_totals() {
    let limits = DriveLimits {
        max_bytes: 10,
        max_files: 2,
    };
    let issues = limits.check(&[
        DriveEntry::file(".env", b"SECRET=1"),
        DriveEntry::file("bin", b"\0"),
        text("big", 10),
    ]);
    assert_eq!(
        issues,
        [
            ContentIssue::Secret {
                path: ".env".to_owned()
            },
            ContentIssue::NulByte {
                path: "bin".to_owned()
            },
            ContentIssue::TooLarge { bytes: 19, max: 10 },
            ContentIssue::TooManyFiles { files: 3, max: 2 },
        ]
    );
}

#[test]
fn an_unread_file_is_counted_but_not_judged_as_text() {
    assert_eq!(
        DriveLimits::default().check(&[DriveEntry {
            path: "huge".to_owned(),
            size: 3 * 1024 * 1024,
            kind: EntryKind::Unread,
        }]),
        [ContentIssue::TooLarge {
            bytes: 3 * 1024 * 1024,
            max: 2 * 1024 * 1024,
        }]
    );
}

// A drive's content: its layout and the limits together.

#[test]
fn a_drive_judges_its_content_by_its_layout_and_the_limits() {
    let drive = mission_drive();
    assert_eq!(
        drive.content_issues(&[
            text("findings/a.md", 1),
            text("milestones/MIL-0001/b.md", 1)
        ]),
        []
    );
    assert_eq!(
        drive.content_issues(&[text("notes.md", 1), text("findings/.env", 1)]),
        [
            ContentIssue::OutsideLayout {
                path: "notes.md".to_owned()
            },
            ContentIssue::Secret {
                path: "findings/.env".to_owned()
            },
        ]
    );
    let mut free = mission_drive();
    free.layout = Layout::Free;
    assert_eq!(free.content_issues(&[text("notes.md", 1)]), []);
    assert_eq!(
        free.content_issues(&[text("a/../b", 1)]),
        [ContentIssue::BadPath {
            path: "a/../b".to_owned(),
            issue: PathIssue::Parent,
        }]
    );
}

// Who may save and restore.

#[test]
fn a_writer_or_the_human_may_save_and_a_reader_or_the_human_may_restore() {
    let mut drive = Drive::new(DriveId::new(1), "scratch", Scope::Project, Layout::Free);
    drive.writers = vec![Role::Coder];
    drive.readers = Readers::Only(vec![Role::Coder, Role::Reviewer]);
    let human = Role::Human(HumanForm::Terminal);
    assert!(drive.may_save(human));
    assert!(drive.may_restore(human));
    assert!(drive.may_save(Role::Coder));
    for role in [Role::Reviewer, Role::Fixer, Role::Author] {
        assert!(!drive.may_save(role), "{role}");
    }
    assert!(drive.may_restore(Role::Coder));
    assert!(drive.may_restore(Role::Reviewer));
    assert!(!drive.may_restore(Role::Fixer));
    assert!(!drive.may_restore(Role::Author));
}

// A drive is restored on other clones, some on case-insensitive file systems, so a tree
// that cannot be written to every disk is refused.

fn clashes(paths: &[&str]) -> Vec<ContentIssue> {
    let entries: Vec<DriveEntry> = paths.iter().map(|path| text(path, 1)).collect();
    Drive::new(DriveId::new(1), "scratch", Scope::Project, Layout::Free)
        .content_issues(&entries)
        .into_iter()
        .filter(|issue| matches!(issue, ContentIssue::Clash { .. }))
        .collect()
}

fn clash(path: &str, other: &str) -> ContentIssue {
    ContentIssue::Clash {
        path: path.to_owned(),
        other: other.to_owned(),
    }
}

#[test]
fn the_same_path_twice_clashes() {
    assert_eq!(clashes(&["a.md", "a.md"]), [clash("a.md", "a.md")]);
}

#[test]
fn two_paths_that_differ_only_by_case_clash() {
    assert_eq!(
        clashes(&["Notes.md", "x.md", "notes.md"]),
        [clash("Notes.md", "notes.md")]
    );
    assert_eq!(
        clashes(&["dir/A.md", "DIR/a.md"]),
        [clash("dir/A.md", "DIR/a.md")]
    );
}

#[test]
fn a_file_and_a_folder_of_the_same_name_clash() {
    assert_eq!(clashes(&["a", "a/b"]), [clash("a", "a/b")]);
    assert_eq!(clashes(&["a/b", "a"]), [clash("a/b", "a")]);
    assert_eq!(clashes(&["A", "a/b"]), [clash("A", "a/b")]);
    assert_eq!(clashes(&["a/b", "a/b/c/d"]), [clash("a/b", "a/b/c/d")]);
}

#[test]
fn each_clashing_pair_is_reported_once() {
    assert_eq!(
        clashes(&["a", "A", "a/b"]),
        [clash("a", "A"), clash("a", "a/b"), clash("A", "a/b")]
    );
}

#[test]
fn names_that_only_look_alike_do_not_clash() {
    assert_eq!(clashes(&["a/b", "ab"]), []);
    assert_eq!(clashes(&["a.md", "b.md"]), []);
    assert_eq!(clashes(&["a/b", "a/c", "b/b"]), []);
}

/// NB-0223: a merge round has no fix round number, so its notes had no folder in the layout.
#[test]
fn the_imposed_layout_gives_each_merge_round_a_folder_of_its_own() {
    for round in 1..=MAX_MERGE_ROUNDS {
        for path in [
            format!("fixes/merge-{round}/notes.md"),
            format!("fixes/merge-{round}/deep/er.md"),
        ] {
            assert_eq!(Layout::Imposed.allows(&path), Ok(()), "{path}");
        }
    }
    for path in [
        "fixes/merge-0/notes.md".to_owned(),
        format!("fixes/merge-{}/notes.md", MAX_MERGE_ROUNDS + 1),
        "fixes/merge-01/notes.md".to_owned(),
        "fixes/merge-/notes.md".to_owned(),
        "fixes/merge-one/notes.md".to_owned(),
        "fixes/merge/notes.md".to_owned(),
        "fixes/merge-1".to_owned(),
    ] {
        assert_eq!(
            Layout::Imposed.allows(&path),
            Err(ContentIssue::OutsideLayout { path: path.clone() }),
            "{path}"
        );
    }
}

#[test]
fn the_refusal_of_a_path_names_the_merge_round_folder() {
    let line = Layout::Imposed.allows("notes.md").unwrap_err().to_string();
    assert!(line.contains("fixes/merge-<n>/"), "{line}");
}

// Images (DEC-0047).

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";
const JPEG: &[u8] = b"\xff\xd8\xff";

fn webp(form: &[u8; 4]) -> Vec<u8> {
    let mut bytes = b"RIFF\x10\x00\x00\x00".to_vec();
    bytes.extend_from_slice(form);
    bytes.extend_from_slice(b"VP8 \0\0");
    bytes
}

fn with(signature: &[u8], rest: &[u8]) -> Vec<u8> {
    [signature, rest].concat()
}

fn kind(path: &str, bytes: &[u8]) -> EntryKind {
    DriveEntry::file(path, bytes).kind
}

#[test]
fn a_png_jpeg_or_webp_named_for_its_format_is_an_image() {
    let png = with(PNG, b"\0\x01\xff any bytes");
    for path in ["a.png", "A.PNG", "dir/Shot.Png"] {
        assert_eq!(
            kind(path, &png),
            EntryKind::Image(ImageFormat::Png),
            "{path}"
        );
    }
    assert_eq!(kind("a.png", PNG), EntryKind::Image(ImageFormat::Png));
    let jpeg = with(JPEG, b"\xe0\0\x10JFIF\0");
    for path in ["b.jpg", "b.JPEG", "b.jpeg", "b.JPG"] {
        assert_eq!(
            kind(path, &jpeg),
            EntryKind::Image(ImageFormat::Jpeg),
            "{path}"
        );
    }
    for path in ["c.webp", "C.WEBP", "c.WebP"] {
        assert_eq!(
            kind(path, &webp(b"WEBP")),
            EntryKind::Image(ImageFormat::Webp),
            "{path}"
        );
    }
    let entry = DriveEntry::file("a.png", &png);
    assert_eq!(entry.size, png.len() as u64);
}

#[test]
fn an_image_with_no_name_before_its_extension_is_not_an_image() {
    let png = with(PNG, b"\0data");
    for path in [".png", ".PNG", "dir/.png"] {
        assert_eq!(kind(path, &png), EntryKind::NulByte, "{path}");
    }
    assert_eq!(kind(".jpg", &with(JPEG, b"\xe0\0")), EntryKind::NulByte);
    assert_eq!(kind(".jpeg", &with(JPEG, b"\xe0\0")), EntryKind::NulByte);
    assert_eq!(kind(".webp", &webp(b"WEBP")), EntryKind::NulByte);
    assert_eq!(
        kind("b.jpg", &with(JPEG, b"\xe0\0")),
        EntryKind::Image(ImageFormat::Jpeg)
    );
    assert_eq!(
        kind("c.webp", &webp(b"WEBP")),
        EntryKind::Image(ImageFormat::Webp)
    );
}

#[test]
fn a_signature_without_its_extension_is_judged_as_bytes() {
    let png = with(PNG, b"\0data");
    for path in [
        "a.jpg",
        "a.txt",
        "a",
        "a.png.txt",
        "png",
        "d.png/a",
        "a.webp",
    ] {
        assert_eq!(kind(path, &png), EntryKind::NulByte, "{path}");
    }
    let png_no_nul = with(PNG, b"data");
    // The PNG signature itself is not UTF-8 (0x89).
    assert_eq!(kind("a.jpg", &png_no_nul), EntryKind::NotUtf8);
    assert_eq!(kind("a.txt", &with(JPEG, b"\xe0")), EntryKind::NotUtf8);
    assert_eq!(kind("a.png", &with(JPEG, b"\xe0")), EntryKind::NotUtf8);
    assert_eq!(kind("a.webp", &with(JPEG, b"\xe0")), EntryKind::NotUtf8);
    assert_eq!(kind("a.jpg", &webp(b"WEBP")), EntryKind::NulByte);
}

#[test]
fn a_near_miss_of_a_signature_is_not_an_image() {
    assert_eq!(kind("b.jpg", b"\xff\xd8"), EntryKind::NotUtf8);
    assert_eq!(kind("b.jpg", b"\xff\xd8\x00"), EntryKind::NulByte);
    assert_eq!(kind("a.png", &PNG[..7]), EntryKind::NotUtf8);
    assert_eq!(kind("c.webp", &webp(b"WAVE")), EntryKind::NulByte);
    assert_eq!(kind("c.webp", b"RIFF"), EntryKind::Text);
    assert_eq!(kind("c.webp", b"RIFF\0\0\0\0WEB"), EntryKind::NulByte);
    assert_eq!(kind("c.webp", b""), EntryKind::Text);
}

#[test]
fn every_other_binary_is_still_refused_whatever_its_name() {
    let gif = b"GIF89a\x01\0\x01\0\x80\0\0";
    assert_eq!(kind("d.gif", gif), EntryKind::NulByte);
    assert_eq!(kind("d.png", gif), EntryKind::NulByte);
    assert_eq!(kind("d.gif", b"GIF89a\xff"), EntryKind::NotUtf8);
    assert_eq!(kind("d.png", b"GIF89a\xff"), EntryKind::NotUtf8);
    assert_eq!(
        kind("e.pdf", b"%PDF-1.7\n\xe2\xe3\xcf\xd3"),
        EntryKind::NotUtf8
    );
    assert_eq!(
        kind("e.png", b"%PDF-1.7\n\xe2\xe3\xcf\xd3"),
        EntryKind::NotUtf8
    );
    assert_eq!(kind("f", b"\x7fELF\x02\x01\x01\0\0"), EntryKind::NulByte);
    assert_eq!(
        kind("f.png", b"\x7fELF\x02\x01\x01\0\0"),
        EntryKind::NulByte
    );
    assert_eq!(kind("arbitrary.png", b"\xc3\x28"), EntryKind::NotUtf8);
}

#[test]
fn a_utf8_text_named_for_an_image_is_still_text() {
    assert_eq!(kind("g.png", b"not an image\n"), EntryKind::Text);
    assert_eq!(kind("g.jpg", "é".as_bytes()), EntryKind::Text);
    assert_eq!(kind("g.webp", b"<svg/>"), EntryKind::Text);
    assert_eq!(kind("logo.svg", b"<svg/>"), EntryKind::Text);
}

fn image(path: &str, size: u64) -> DriveEntry {
    DriveEntry {
        path: path.to_owned(),
        size,
        kind: EntryKind::Image(ImageFormat::Png),
    }
}

#[test]
fn a_folder_of_images_and_text_within_the_caps_has_no_issue() {
    let drive = Drive::new(DriveId::new(1), "scratch", Scope::Project, Layout::Free);
    let entries = [
        DriveEntry::file("a.png", &with(PNG, b"\0x")),
        DriveEntry::file("b.jpg", &with(JPEG, b"\xe0")),
        DriveEntry::file("c.webp", &webp(b"WEBP")),
        DriveEntry::file("notes.md", b"text\n"),
    ];
    assert_eq!(drive.content_issues(&entries), []);
}

#[test]
fn an_image_is_judged_as_any_file_by_secret_names_caps_and_layout() {
    let limits = DriveLimits {
        max_bytes: 10,
        max_files: 2,
    };
    assert_eq!(
        limits.check(&[image("id_rsa.png", 1)]),
        [ContentIssue::Secret {
            path: "id_rsa.png".to_owned()
        }]
    );
    assert_eq!(
        limits.check(&[image(".env.png", 1)]),
        [ContentIssue::Secret {
            path: ".env.png".to_owned()
        }]
    );
    assert_eq!(
        limits.check(&[image("a.png", 6), image("b.png", 5)]),
        [ContentIssue::TooLarge { bytes: 11, max: 10 }]
    );
    assert_eq!(
        limits.check(&[image("a.png", 1), image("b.png", 1), image("c.png", 1)]),
        [ContentIssue::TooManyFiles { files: 3, max: 2 }]
    );
    let issues =
        mission_drive().content_issues(&[image("notes.png", 1), image("findings/ok.png", 1)]);
    assert_eq!(
        issues,
        [ContentIssue::OutsideLayout {
            path: "notes.png".to_owned()
        }]
    );
}

#[test]
fn the_refusals_of_a_binary_name_the_accepted_images() {
    for issue in [
        ContentIssue::NotUtf8 {
            path: "x".to_owned(),
        },
        ContentIssue::NulByte {
            path: "x".to_owned(),
        },
    ] {
        let message = issue.to_string();
        for name in ["PNG", "JPEG", "WebP"] {
            assert!(message.contains(name), "{message}");
        }
    }
    let message = ContentIssue::NotUtf8 {
        path: "x".to_owned(),
    }
    .to_string();
    assert!(message.contains("not valid UTF-8"), "{message}");
    assert!(
        ContentIssue::NulByte {
            path: "x".to_owned()
        }
        .to_string()
        .contains("holds a NUL byte")
    );
}
