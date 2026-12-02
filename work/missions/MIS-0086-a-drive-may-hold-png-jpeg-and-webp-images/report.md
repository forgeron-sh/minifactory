# MIS-0086 report

Complete: every checklist line is met. Not pushed, as asked.

## What was built

`EntryKind::Image(ImageFormat)` and `ImageFormat` (`Png`, `Jpeg`, `Webp`) in `content.rs`, exported from `lib.rs`. `DriveEntry::file` gives `Image` when the bytes begin with the format's signature and the last path segment ends with one of its extensions, compared without case; anything else goes through `EntryKind::of_bytes`, unchanged. `DriveLimits::check` accepts `Image` like `Text`. The `NotUtf8` and `NulByte` messages keep their words and add "and is no PNG, JPEG or WebP image named for its format". No store or CLI code changed: they already read, write and restore bytes. `docs/getting-started.md` says a drive holds text and the three image formats and nothing else.

## Checklist

| line | proof |
| --- | --- |
| images by signature and name | model `a_png_jpeg_or_webp_named_for_its_format_is_an_image` (`a.png`, `A.PNG`, `b.jpg`, `b.JPEG`, `c.webp`, NUL bytes after the signature) |
| near misses and other binaries | `a_signature_without_its_extension_is_judged_as_bytes`, `a_near_miss_of_a_signature_is_not_an_image`, `every_other_binary_is_still_refused_whatever_its_name`, `a_utf8_text_named_for_an_image_is_still_text` |
| content_issues | `a_folder_of_images_and_text_within_the_caps_has_no_issue`, `an_image_is_judged_as_any_file_by_secret_names_caps_and_layout`, `the_refusals_of_a_binary_name_the_accepted_images` |
| store | `a_folder_of_images_beside_text_is_saved_and_restored_byte_for_byte`, `a_folder_holding_a_gif_is_refused_naming_it_and_writes_nothing` (store `drives.rs`) |
| binary | cli `the_three_images_are_saved_synced_and_restored_in_a_second_clone_unchanged`, `a_save_of_a_gif_exits_1_naming_it_and_leaves_the_head`, diff `a_changed_image_is_listed_as_binary_with_no_hunk` |
| preserved | cli `note_import::an_image_beside_a_note_is_skipped_as_not_utf8_text`; no existing assertion changed |
| docs | `grep -n "WebP" docs/getting-started.md` prints line 254 |
| fmt, clippy, tests | fmt clean, clippy no warning; `cargo test --workspace`: cli unit 519, cli integration 846 (1 ignored, as before), model 550, store 385, others 1 and 2; 0 failed |

## Tests seen failing before the code (commit ac5e626)

Model: `a_png_jpeg_or_webp_named_for_its_format_is_an_image`, `a_folder_of_images_and_text_within_the_caps_has_no_issue`, `the_refusals_of_a_binary_name_the_accepted_images`. The other new model tests pass before the code: they guard the refusals and text.
Store: both new tests failed (the PNG was refused as NulByte).
CLI (milestone 2 needs no code beyond milestone 1): the four new tests were run on ac5e626 with the new test files copied in; all four failed. The GIF test fails there only because its setup saves images first.

## Repeated runs

The store `drives` tests (42) and the CLI `drive::`, `diff::`, `note_import::` tests (70): 5 runs in a row, all green.

## Rulings and notes

- Two of my model tests were wrong and were corrected in the milestone 1 code commit (5fe3cf6): a valid JPEG named `.jpg` is an image, and the message check looks for "PNG", "JPEG" and "WebP" one by one, since the message says "PNG, JPEG or WebP" as the milestone words it.
- The image milestone's tests commit (ac5e626) carries the store tests of milestone 2 too; each commit compiles alone.
- Notebook candidate: `drive restore` and `diff` refuse a hand-built save holding an unnamed binary with "not valid UTF-8" plus the new words, which is the intended message.
