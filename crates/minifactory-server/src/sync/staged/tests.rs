//! MIS-0270 milestone 2: a file too large for a message is staged chunk by chunk on the
//! connection and joins the batch that names it.

use minifactory_protocol::{PAGE_BYTES, UploadChunk, chunk_of, chunks_of, hash_of};

use super::*;

fn content(size: usize) -> Vec<u8> {
    (0..size).map(|n| u8::try_from(n % 251).unwrap()).collect()
}

fn chunk(batch: &str, path: &str, whole: &[u8], index: u32) -> UploadChunk {
    UploadChunk {
        batch: batch.to_owned(),
        path: path.to_owned(),
        base: Some(4),
        index,
        chunks: chunks_of(whole.len() as u64),
        size: whole.len() as u64,
        hash: hash_of(whole),
        content: chunk_of(whole, index).to_vec(),
    }
}

#[test]
fn chunks_in_any_order_become_the_change_of_the_batch_that_names_them() {
    let whole = content(PAGE_BYTES * 2 + 10);
    let mut staging = Staging::default();
    for index in [2, 0, 1] {
        staging.add(chunk("b1", "big.bin", &whole, index)).unwrap();
    }
    // A chunk sent again is the same chunk.
    staging.add(chunk("b1", "big.bin", &whole, 1)).unwrap();
    let changes = staging.take("b1").unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].path, "big.bin");
    assert_eq!(changes[0].base, Some(4));
    assert_eq!(changes[0].content.as_deref(), Some(whole.as_slice()));
    // Taken once.
    assert!(staging.take("b1").unwrap().is_empty());
}

#[test]
fn a_batch_with_nothing_staged_gets_no_extra_change() {
    let mut staging = Staging::default();
    assert!(staging.take("none").unwrap().is_empty());
}

#[test]
fn a_file_whose_hash_does_not_match_is_refused_when_its_last_chunk_arrives() {
    let whole = content(PAGE_BYTES + 5);
    let mut staging = Staging::default();
    staging.add(chunk("b1", "big.bin", &whole, 0)).unwrap();
    let mut last = chunk("b1", "big.bin", &whole, 1);
    last.content[0] ^= 1;
    let refusal = staging.add(last).unwrap_err();
    assert!(refusal.to_string().contains("big.bin"), "{refusal}");
    assert!(staging.take("b1").unwrap().is_empty());
}

#[test]
fn a_batch_that_names_a_file_with_chunks_missing_is_refused_naming_the_file() {
    let whole = content(PAGE_BYTES * 2);
    let mut staging = Staging::default();
    staging.add(chunk("b1", "big.bin", &whole, 0)).unwrap();
    let refusal = staging.take("b1").unwrap_err();
    assert!(refusal.to_string().contains("big.bin"), "{refusal}");
}

#[test]
fn a_chunk_past_the_count_or_that_disagrees_with_the_first_is_refused() {
    let whole = content(PAGE_BYTES * 2);
    let mut staging = Staging::default();
    staging.add(chunk("b1", "big.bin", &whole, 0)).unwrap();
    let mut past = chunk("b1", "big.bin", &whole, 1);
    past.index = 2;
    assert!(staging.add(past).is_err());
    let mut other = chunk("b1", "big.bin", &whole, 1);
    other.hash = hash_of(b"another file");
    assert!(staging.add(other).is_err());
}

#[test]
fn a_connection_cannot_stage_more_than_the_cap() {
    let whole = content(PAGE_BYTES);
    let mut staging = Staging::default();
    let mut refused = false;
    for batch in 0..=(MAX_STAGED / PAGE_BYTES) {
        let mut one = chunk(&format!("b{batch}"), "big.bin", &whole, 0);
        one.chunks = 2;
        one.size = (PAGE_BYTES * 2) as u64;
        refused |= staging.add(one).is_err();
    }
    assert!(refused, "no cap on what a connection stages");
}

#[test]
fn a_file_cannot_be_spread_over_chunks_smaller_than_a_page() {
    let whole = content(PAGE_BYTES * 2);
    let mut staging = Staging::default();
    let mut tiny = chunk("b1", "big.bin", &whole, 0);
    tiny.content.truncate(1);
    assert!(staging.add(tiny).is_err());
    // A refused chunk leaves nothing behind.
    assert!(staging.take("b1").unwrap().is_empty());
}
