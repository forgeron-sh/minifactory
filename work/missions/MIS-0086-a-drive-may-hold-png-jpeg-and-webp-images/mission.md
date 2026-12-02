+++
id = "MIS-0086"
title = "Drives: a drive may hold PNG, JPEG and WebP images beside text, and refuses every other binary"
status = "draft"
lane = "full"
difficulty = "medium"
model = "sonnet"
decided = ["DEC-0004", "DEC-0018", "DEC-0047"]
context = [
  "CLAUDE.md",
  "work/decisions/DEC-0047-drives-have-four-scopes.md",
  "work/decisions/DEC-0018-drive-size-limits.md",
  "crates/minifactory-model/src/drive/content.rs",
  "crates/minifactory-cli/src/diff.rs",
]
touches = [
  "crates/minifactory-model/src/lib.rs",
  "crates/minifactory-model/src/drive/content.rs",
  "crates/minifactory-model/src/drive/content/tests.rs",
  "crates/minifactory-store/tests/store/drives.rs",
  "crates/minifactory-cli/tests/cli/drive.rs",
  "crates/minifactory-cli/tests/cli/diff.rs",
  "crates/minifactory-cli/tests/cli/note_import.rs",
  "docs/getting-started.md",
]
drives = []
+++

## Objective

A drive holds text only today: `drive save` refuses a file that is not UTF-8 or holds a NUL byte (DEC-0004; MIS-0081's report met it). DEC-0047 lets a drive hold PNG, JPEG and WebP images beside text, within the caps of DEC-0018, and refuses every other binary, so a screenshot of a terminal view can prove a defect. After this mission `drive save`, `run`'s saves and `drive restore` accept those three formats, byte for byte, and `drive diff` lists a changed image as binary; a GIF, a PDF, an executable or arbitrary bytes are still refused, each naming the file. The rule lives in the model's content rules, which every save and restore already applies. This mission starts from MIS-0085 once it is valid.

## Scope

**Out of scope.**
- Any image format other than PNG, JPEG and WebP (GIF, SVG as an image, AVIF, HEIC, BMP, TIFF): DEC-0047 names three. An SVG is text and is saved as text, unchanged.
- Decoding, resizing, thumbnails, or showing an image in the terminal, `show`, the view or `drive diff`: an image is listed as a binary file, as `diff` already lists one.
- Reading an image in the archive drive named `notebook` as a note: `notebook` and `note import` keep skipping a file that is not UTF-8, with their reason (exists).
- Per-format caps or an image count: the drive's caps of DEC-0018 count image bytes and files like text.

**Accepted risks.**
- An image is recognised by its signature (its first bytes) and its file name's extension, not decoded: a file that begins with a PNG signature and is named `.png` is saved whatever follows. Decoding would need a dependency, and the caps bound what such a file can carry. No secret rule changes: a file named like a secret is refused whatever it holds.

**Review focus.**
- The signature and extension pairs, each format with each extension, in either case, and the near misses (milestone 1).
- A binary that is not one of the three, with and without NUL bytes, named `.png` and named otherwise (milestone 1).
- A save, a sync to a second clone and a restore keeping an image's bytes identical, through the binary (milestone 2).

## Milestones

1. **The content rules accept PNG, JPEG and WebP and refuse every other binary, tests first.** `EntryKind` gains `Image(ImageFormat)`, with `ImageFormat` `Png`, `Jpeg`, `Webp` in `content.rs`, exported from `lib.rs`. `DriveEntry::file(path, bytes)` (exists) gives `Image` when the bytes begin with the format's signature and the path's last segment ends with one of its extensions, compared without case: PNG, the 8 bytes `89 50 4E 47 0D 0A 1A 0A`, `.png`; JPEG, `FF D8 FF`, `.jpg` or `.jpeg`; WebP, `RIFF` at 0 and `WEBP` at 8, `.webp`. Every other file is judged as today (`EntryKind::of_bytes`, exists, unchanged): text, `NotUtf8` or `NulByte`. `DriveLimits::check` accepts `Image` as it accepts `Text`; the secret names, the caps, the layout and the clashes judge it as any file. The messages of `NotUtf8` and `NulByte` keep their present words and add that the file is no PNG, JPEG or WebP image named for its format, so the CLI test reading "not valid UTF-8" still passes. Every match on `EntryKind` gains its arm in the same commit. Unit tests first in `content/tests.rs`, one per case of the checklist's first two lines. Leaves the end-to-end proof to milestone 2.

2. **An image goes through save, sync, restore and diff unchanged, tests first.** No code beyond milestone 1 is expected: the store reads, writes and restores bytes (exists), and `diff::compare` lists bytes that are not UTF-8 as binary (exists). Store tests first in `tests/store/drives.rs`: a folder holding a PNG, a JPEG and a WebP beside a text file is saved, and `restore_drive` in another folder writes each file byte for byte; a folder holding a GIF is refused naming it, with nothing written. End-to-end tests first in `tests/cli/drive.rs` and `tests/cli/diff.rs`: the human saves the three images, a second clone syncs and restores them identical; `drive diff` after the PNG changes prints `file binary <path>`; `drive save` with a GIF exits 1 naming it and the content ref is unchanged. In `tests/cli/note_import.rs`, an archive drive holding a PNG beside a note imports the note and skips the PNG with the reason it gives for a file that is not UTF-8. If a test here fails on milestone 1's code, the cause is a store or CLI path that reads drive files as text: fix it inside `touches` or stop and say so in the report.

## Checklist

- [ ] `DriveEntry::file` gives `Image(Png)` for `a.png` and `A.PNG` holding the PNG signature then any bytes, NUL bytes included; `Image(Jpeg)` for `b.jpg` and `b.JPEG` holding `FF D8 FF …`; `Image(Webp)` for `c.webp` holding `RIFF`, four bytes, `WEBP …`. Shown by unit tests in `content/tests.rs`.
- [ ] `DriveEntry::file` gives `NotUtf8` or `NulByte`, as `of_bytes` does, for: the PNG signature named `a.jpg`, `a.txt` and `a` (no extension); `FF D8` alone named `b.jpg`; `RIFF` with `WAVE` at 8 named `c.webp`; a GIF (`GIF89a…`) named `d.gif` and `d.png`; a PDF (`%PDF-` then bytes that are not UTF-8) named `e.pdf`; an ELF header named `f`. A UTF-8 text named `g.png` is still `Text`. Shown by unit tests.
- [ ] `Drive::content_issues` gives no issue for a folder of a PNG, a JPEG, a WebP and a text file within the caps; it gives `Secret` for an image named `id_rsa.png`, `TooLarge` for images over the byte cap and `TooManyFiles` over the file cap, and `OutsideLayout` for an image outside the imposed layout's folders. The `NotUtf8` and `NulByte` messages name PNG, JPEG and WebP, and the first still contains "not valid UTF-8". Shown by unit tests.
- [ ] `save_drive` of a folder holding a PNG, a JPEG, a WebP and a text file writes one commit, and `restore_drive` into another folder writes each file with identical bytes; a folder holding a GIF is refused with `DriveContent` naming it and the content ref unchanged. Shown by store tests in `tests/store/drives.rs`.
- [ ] Through the binary: `drive save` of the three images exits 0; after `sync`, `drive restore` in a second clone writes the three files byte for byte; `drive diff` after the PNG is changed and saved again prints `file binary <path>` for it and no hunk; `drive save` of a folder holding a GIF exits 1 naming the GIF, with the drive's head unchanged. Shown by end-to-end tests in `tests/cli/drive.rs` and `tests/cli/diff.rs`.
- [ ] Preserved behaviour: `note import` of an archive drive holding a PNG and one note imports the note and skips the PNG with the reason "it is not UTF-8 text"; every existing test passes with its assertions unchanged. `git diff --stat` against the starting commit lists only files in `touches` and this mission's folder.
- [ ] `docs/getting-started.md` says, where it describes drives, that a drive holds text and PNG, JPEG and WebP images, and nothing else. Shown by `grep -n "WebP" docs/getting-started.md`.
- [ ] `cargo fmt`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass, and the code rules of `CLAUDE.md` hold.
- [ ] The report maps each checklist line to the test or command that proves it, with its output.

## Notes for the coder

**Why the context entries are there.** DEC-0047 is the rule ("a drive may hold images (PNG, JPEG, WebP) beside text, within the size limits of DEC-0018; every other binary is refused"). DEC-0018 sets the caps an image counts against. `content.rs` holds every content rule; the store calls it on save and on restore, so one change there covers `drive save`, `run`'s saves, `restore` and `worktree`. `diff.rs` already lists bytes that are not UTF-8 as binary.

**Choices made by the author.**
- Signature and extension together: the signature alone would let a file named `notes.md` hold a PNG that every text tool then misreads; the extension alone would let any binary through by its name.
- No dependency and no decoding: DEC-0047 asks to accept three formats and refuse the rest, and the caps bound what a crafted file can carry (Accepted risks).
- A near miss keeps today's issue, with a message that names the accepted formats, rather than a new issue variant: the human reads one line saying what would have been accepted, and the CLI's matches on `ContentIssue` do not change.
- Lane `full`: a content rule of the store that a crafted file targets. Difficulty `medium`: small and clear, with one end-to-end risk (a text-only path). Model from the mapping in `work/FLOW.md`.

**Existing code to reuse.** `DriveEntry::file`, `EntryKind::of_bytes`, `DriveLimits::check`, `is_secret` in `content.rs`; the save and restore helpers of `tests/store/drives.rs`; `Repo`, `run_as`, the two-clone helpers of `tests/cli/sync.rs` (read, do not edit) and `tests/cli/drive.rs`.

**Stop conditions.** If a store or CLI path outside `touches` reads drive files as text and breaks on an image, stop and say which. If a decision listed above looks wrong, stop and say so; do not edit it.
