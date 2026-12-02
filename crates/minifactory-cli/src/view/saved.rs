//! The human's own views, kept per user in `views.toml` next to `agent.toml` (DEC-0061).

use super::views::{View, ViewPage};

/// The human's views of every page, and what stops them being written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SavedViews {
    refusal: Option<String>,
}

impl SavedViews {
    /// Views that live in memory only, for a test of the screen.
    #[cfg(test)]
    pub fn in_memory() -> Self {
        Self::default()
    }

    /// The human's views of `page`, in the order they were made.
    pub fn own(&self, _page: ViewPage) -> &[View] {
        &[]
    }

    /// Why nothing is written, when that is so.
    pub fn refusal(&self) -> Option<&str> {
        self.refusal.as_deref()
    }
}
