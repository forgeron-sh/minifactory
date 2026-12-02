# MIS-0086 review 1

- Reviewed head: e7c42e1 (work 0fb525d..e7c42e1)
- Verdict: **valid**
- Blocking findings: none
- Chores: none

## Commands

- `cargo fmt --check`: clean. `cargo clippy --workspace --all-targets -- -D warnings`: no warning.
- `cargo test --workspace` (run as root): cli unit 519, cli integration 846 (1 ignored, as before), model 550, store 385, others 1 and 2; 0 failed. The red CI of the branch (MIS-0089, non-root cleanup) was not met here and is not judged.
- Dependencies: `git diff 0fb525d e7c42e1 -- '*Cargo*'` is empty. No dependency added.
- `git diff --stat`: only files in `touches` plus this mission's folder.

## Checklist

| line | covering test | result |
| --- | --- | --- |
| signature and extension give Image | model `a_png_jpeg_or_webp_named_for_its_format_is_an_image` | read, fails on ac5e626, passes |
| near misses and other binaries refused | model `a_signature_without_its_extension_is_judged_as_bytes`, `a_near_miss_of_a_signature_is_not_an_image`, `every_other_binary_is_still_refused_whatever_its_name`, `a_utf8_text_named_for_an_image_is_still_text` | pass (guards, pass on old code by design) |
| content_issues, caps, secret, layout, messages | model `a_folder_of_images_and_text_within_the_caps_has_no_issue`, `an_image_is_judged_as_any_file_by_secret_names_caps_and_layout`, `the_refusals_of_a_binary_name_the_accepted_images` | pass; first and third fail on ac5e626 |
| store save and restore, GIF refused | store `drives::a_folder_of_images_beside_text_is_saved_and_restored_byte_for_byte`, `a_folder_holding_a_gif_is_refused_naming_it_and_writes_nothing` | both fail on ac5e626, pass |
| through the binary | cli `the_three_images_are_saved_synced_and_restored_in_a_second_clone_unchanged`, `a_save_of_a_gif_exits_1_naming_it_and_leaves_the_head`, diff `a_changed_image_is_listed_as_binary_with_no_hunk` | pass |
| preserved note import | cli `note_import::an_image_beside_a_note_is_skipped_as_not_utf8_text` | pass |
| docs | `grep -n WebP docs/getting-started.md` prints line 254 | pass |
| report maps lines | report.md table | present |

## Attempts to break

- Accepted only on signature plus extension: read `DriveEntry::file`; it takes `Image` only when `matches` and `named` both hold on the last path segment. A PNG named `.jpg`, `.txt` or no extension falls to `of_bytes` and gets `NotUtf8` (0x89 is not UTF-8). A GIF named `.gif` or `.png`, a truncated signature (`89 50 4E 47`, `FF D8`), `RIFF` without `WEBP` at 8 (`get(8..12)` cannot index out of range on a short buffer), a text file named `.png` kept as `Text`: all covered by the unit tests above, and each keeps its refusal.
- A directory named `x.png/` with a file inside: only the last segment is tested, so no bypass.
- Size caps: `DriveLimits::check` treats `Image` like `Text` in the match, and the cap checks sit outside that match; `TooLarge`, `TooManyFiles`, `Secret`, `OutsideLayout` are tested for an image.
- Both the save path (`drive.rs:163`) and the restore path (`drive.rs:583`) build entries with `DriveEntry::file`, so no second route to the kind. `Found::Other(EntryKind::Text)` at line 122 is a non-file placeholder, not a bypass.
- Old-code run in a worktree outside the repository with its own build directory, at ac5e626: model 3 and store 2 new tests fail, as the report says. The CLI tests were not rerun there (the report says all four fail there).
- Existing tests: the diff of `content/tests.rs` removes no line, and no existing assertion is weakened.

## Process

Tests commit ac5e626 precedes the code commit 5fe3cf6; the report says each commit compiles alone (not rebuilt here). The milestone 2 tests were added after the code and pass on it, as the mission allows ("no code beyond milestone 1").

## Notebook candidates

- kind `question`: a file named exactly `.png` (extension only, empty stem) with a PNG signature is accepted as an image. Read literally, "ends with one of its extensions" allows it, and it is harmless. No action proposed.
- kind `note`: `content.rs` module doc line 3 exceeds the usual wrap width (cheap to fix, formatting only; `cargo fmt` accepts it).

## Notebook upkeep

No open note on a file this mission touched was named by the mission; none proposed.
