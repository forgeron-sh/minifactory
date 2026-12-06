//! Files too large for a batch's message, sent as numbered chunks before the batch that
//! names them (DEC-0117). The chunks wait here, on the connection, until the batch arrives,
//! and join it as one more change each. Nothing is written until the batch is.

use std::collections::BTreeMap;

use minifactory_protocol::{FileChange, PAGE_BYTES, Refusal, UploadChunk, chunks_of, hash_of};

/// What a connection may hold staged: a drive is capped at 50 MB (DEC-0018), so one
/// batch of the largest drive fits and a client that never sends the batch cannot fill
/// the server.
pub const MAX_STAGED: usize = 64 * 1024 * 1024;

#[cfg(test)]
mod tests;

struct Partial {
    base: Option<u64>,
    chunks: u32,
    size: u64,
    hash: String,
    parts: BTreeMap<u32, Vec<u8>>,
}

impl Partial {
    fn held(&self) -> usize {
        self.parts.values().map(Vec::len).sum()
    }

    fn assemble(&self, path: &str) -> Result<Vec<u8>, Refusal> {
        let mut whole = Vec::new();
        for part in self.parts.values() {
            whole.extend_from_slice(part);
        }
        if u64::try_from(whole.len()).ok() != Some(self.size) || hash_of(&whole) != self.hash {
            return Err(Refusal::bad_request(format!(
                "{path} was not received as it was sent: its chunks do not add up to its size and hash"
            )));
        }
        Ok(whole)
    }
}

/// The chunks a connection has sent, by batch and path.
#[derive(Default)]
pub struct Staging {
    files: BTreeMap<(String, String), Partial>,
    held: usize,
}

impl Staging {
    pub fn add(&mut self, chunk: UploadChunk) -> Result<(), Refusal> {
        let path = chunk.path.clone();
        let bad = |why: &str| Refusal::bad_request(format!("{path}: {why}"));
        // Every chunk but the last is a whole page, and the last is what remains: a client
        // cannot spread a file over millions of tiny chunks, each a map entry of its own.
        let last = chunk.chunks.saturating_sub(1);
        let expected = if chunk.index == last {
            usize::try_from(chunk.size).ok().and_then(|size| {
                size.checked_sub(PAGE_BYTES.saturating_mul(usize::try_from(last).ok()?))
            })
        } else {
            Some(PAGE_BYTES)
        };
        if chunk.chunks == 0
            || chunk.size > u64::try_from(MAX_STAGED).unwrap_or(u64::MAX)
            || chunk.chunks != chunks_of(chunk.size)
            || chunk.index >= chunk.chunks
            || expected != Some(chunk.content.len())
        {
            return Err(bad("a chunk that does not fit the file it names"));
        }
        let key = (chunk.batch.clone(), chunk.path.clone());
        if let Some(partial) = self.files.get(&key)
            && (partial.base != chunk.base
                || partial.chunks != chunk.chunks
                || partial.size != chunk.size
                || partial.hash != chunk.hash)
        {
            return Err(bad("chunks that disagree on the file they belong to"));
        }
        let before = self
            .files
            .get(&key)
            .and_then(|partial| partial.parts.get(&chunk.index))
            .map_or(0, Vec::len);
        if self.held - before + chunk.content.len() > MAX_STAGED {
            return Err(bad("more is staged on this connection than it may hold"));
        }
        self.held = self.held - before + chunk.content.len();
        let partial = self.files.entry(key.clone()).or_insert_with(|| Partial {
            base: chunk.base,
            chunks: chunk.chunks,
            size: chunk.size,
            hash: chunk.hash.clone(),
            parts: BTreeMap::new(),
        });
        partial.parts.insert(chunk.index, chunk.content);
        let complete = u32::try_from(partial.parts.len()).ok() == Some(partial.chunks);
        if complete && let Err(refusal) = partial.assemble(&path) {
            self.drop_file(&key);
            return Err(refusal);
        }
        Ok(())
    }

    fn drop_file(&mut self, key: &(String, String)) {
        if let Some(partial) = self.files.remove(key) {
            self.held -= partial.held();
        }
    }

    /// The files staged for `batch`, as changes, and forgotten. A file with chunks missing
    /// refuses the batch.
    pub fn take(&mut self, batch: &str) -> Result<Vec<FileChange>, Refusal> {
        let keys: Vec<(String, String)> = self
            .files
            .keys()
            .filter(|(staged, _)| staged == batch)
            .cloned()
            .collect();
        let mut changes = Vec::new();
        let mut failure = None;
        for key in keys {
            let Some(partial) = self.files.get(&key) else {
                continue;
            };
            let complete = u32::try_from(partial.parts.len()).ok() == Some(partial.chunks);
            let built = if complete {
                partial.assemble(&key.1)
            } else {
                Err(Refusal::bad_request(format!(
                    "{} has {} of {} chunks: the batch was sent before the file was",
                    key.1,
                    partial.parts.len(),
                    partial.chunks
                )))
            };
            let base = partial.base;
            self.drop_file(&key);
            match built {
                Ok(content) => changes.push(FileChange {
                    path: key.1,
                    base,
                    content: Some(content),
                }),
                Err(refusal) => failure = failure.or(Some(refusal)),
            }
        }
        match failure {
            Some(refusal) => Err(refusal),
            None => Ok(changes),
        }
    }
}
