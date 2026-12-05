//! The files of one drive save, as one HTTP body. JSON would carry bytes as numbers or
//! need base64; a length-prefixed frame needs neither and no dependency.
//!
//! The frame is `MFB1`, then for each file: the path's length as a little-endian u32,
//! the path in UTF-8, the content's length as a little-endian u64, the content.

use thiserror::Error;

const MAGIC: &[u8; 4] = b"MFB1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BundleFile {
    /// With `/` between segments, relative to the drive's folder.
    pub path: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bundle {
    pub files: Vec<BundleFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum BundleError {
    #[error("the body is no drive bundle: it does not start with MFB1")]
    Magic,
    #[error("the bundle ends inside file {index}")]
    Truncated { index: usize },
    #[error("the path of file {index} is not UTF-8")]
    Path { index: usize },
    #[error("a file of the bundle is larger than this machine can address")]
    TooLarge,
}

impl Bundle {
    pub fn encode(&self) -> Result<Vec<u8>, BundleError> {
        let mut out = MAGIC.to_vec();
        for file in &self.files {
            let path = u32::try_from(file.path.len()).map_err(|_| BundleError::TooLarge)?;
            let size = u64::try_from(file.bytes.len()).map_err(|_| BundleError::TooLarge)?;
            out.extend_from_slice(&path.to_le_bytes());
            out.extend_from_slice(file.path.as_bytes());
            out.extend_from_slice(&size.to_le_bytes());
            out.extend_from_slice(&file.bytes);
        }
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, BundleError> {
        let mut rest = bytes
            .strip_prefix(MAGIC.as_slice())
            .ok_or(BundleError::Magic)?;
        let mut files = Vec::new();
        while !rest.is_empty() {
            let index = files.len();
            let truncated = BundleError::Truncated { index };
            let (length, after) = rest.split_first_chunk::<4>().ok_or(truncated.clone())?;
            let length =
                usize::try_from(u32::from_le_bytes(*length)).map_err(|_| BundleError::TooLarge)?;
            let (path, after) = after.split_at_checked(length).ok_or(truncated.clone())?;
            let path = std::str::from_utf8(path).map_err(|_| BundleError::Path { index })?;
            let (size, after) = after.split_first_chunk::<8>().ok_or(truncated.clone())?;
            let size =
                usize::try_from(u64::from_le_bytes(*size)).map_err(|_| BundleError::TooLarge)?;
            let (content, after) = after.split_at_checked(size).ok_or(truncated)?;
            files.push(BundleFile {
                path: path.to_owned(),
                bytes: content.to_vec(),
            });
            rest = after;
        }
        Ok(Self { files })
    }
}
