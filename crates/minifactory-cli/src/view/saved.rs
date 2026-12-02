//! The human's own views, kept per user in `views.toml` next to `agent.toml` (DEC-0061).

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::views::{View, ViewPage};

/// The human's views of every page, and what stops them being written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SavedViews {
    /// Where the views are written; none when nothing can be.
    file: Option<PathBuf>,
    own: BTreeMap<ViewPage, Vec<View>>,
    /// Why nothing is written: the line `n`, `e` and `d` refuse with.
    refusal: Option<String>,
    /// What the status line says all along: the file that was refused, or not read.
    note: Option<String>,
}

impl SavedViews {
    /// No views of the human's own, and nowhere to write them.
    pub fn none() -> Self {
        Self {
            refusal: Some("cannot place views.toml: no configuration directory here".to_owned()),
            ..Self::default()
        }
    }

    /// Views that live in memory only, for a test of the screen.
    #[cfg(test)]
    pub fn in_memory() -> Self {
        Self::default()
    }

    /// The human's views of `page`, in the order they were made.
    pub fn own(&self, page: ViewPage) -> &[View] {
        self.own.get(&page).map_or(&[], Vec::as_slice)
    }

    /// Why nothing is written, when that is so.
    pub fn refusal(&self) -> Option<&str> {
        self.refusal.as_deref()
    }

    /// The line the status shows all along, when the file was refused or not read.
    pub fn note(&self) -> Option<&str> {
        self.note.as_deref()
    }

    /// Adds `view` to `page`, or replaces the human's view at `index`. Returns the index
    /// the view has among the human's. Nothing changes when it cannot be kept.
    pub fn save(
        &mut self,
        page: ViewPage,
        index: Option<usize>,
        view: View,
    ) -> Result<usize, String> {
        let mut own = self.own.clone();
        let views = own.entry(page).or_default();
        let at = match index.and_then(|at| views.get_mut(at).map(|slot| (at, slot))) {
            Some((at, slot)) => {
                *slot = view;
                at
            }
            None => {
                views.push(view);
                views.len() - 1
            }
        };
        self.write(own)?;
        Ok(at)
    }

    /// Removes the human's view at `index` of `page`.
    pub fn delete(&mut self, page: ViewPage, index: usize) -> Result<(), String> {
        let mut own = self.own.clone();
        if let Some(views) = own.get_mut(&page)
            && index < views.len()
        {
            views.remove(index);
        }
        self.write(own)
    }

    fn write(&mut self, own: BTreeMap<ViewPage, Vec<View>>) -> Result<(), String> {
        if let Some(line) = &self.refusal {
            return Err(line.clone());
        }
        self.own = own;
        Ok(())
    }
}
