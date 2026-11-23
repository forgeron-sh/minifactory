//! The content hash of files, which the CLI records when a work item's tests are
//! written and when its implementation is done (DEC-0003).

use std::path::Path;

use minifactory_model::ContentHash;

use crate::{Store, StoreError};

impl Store {
    /// The hash of the files at `paths`, each a file or a directory of files.
    pub fn content_hash(&self, paths: &[impl AsRef<Path>]) -> Result<ContentHash, StoreError> {
        let _ = paths;
        Err(StoreError::Unhashable {
            path: self.common_dir().to_path_buf(),
            reason: "not written yet".to_owned(),
        })
    }
}
