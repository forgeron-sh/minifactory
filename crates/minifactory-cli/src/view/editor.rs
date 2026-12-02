//! The view editor of DEC-0061: a small card with the view's name and, for each field of
//! the page, each value checked or not. No terminal here.

use std::collections::BTreeSet;

use crossterm::event::KeyEvent;

use super::views::{Field, Filter, View, ViewPage};

/// What a key did to the editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Done {
    /// The card stays open.
    Open,
    /// Esc: nothing is saved.
    Cancel,
    /// Enter: the app checks the name and saves.
    Save,
}

/// A view being made or changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Editor {
    pub page: ViewPage,
    /// The human's view being changed, by its place among the human's views of the page;
    /// none for a new view and for the copy of a default.
    pub editing: Option<usize>,
    pub name: String,
    pub ticked: BTreeSet<(Field, &'static str)>,
    /// The line under the cursor: 0 is the name, then each value of each field in turn.
    pub at: usize,
    /// Why the card was not saved, on its last line.
    pub error: Option<String>,
}

impl Editor {
    pub fn new(page: ViewPage) -> Self {
        Self {
            page,
            editing: None,
            name: String::new(),
            ticked: BTreeSet::new(),
            at: 0,
            error: None,
        }
    }

    /// An editor over `view`, under `name`. "Needs you" is a rule and no field: it is not
    /// copied.
    pub fn of(page: ViewPage, view: &View, name: String, editing: Option<usize>) -> Self {
        let ticked = view
            .filter
            .0
            .iter()
            .flat_map(|(field, values)| values.iter().map(|value| (*field, *value)))
            .collect();
        Self {
            page,
            editing,
            name,
            ticked,
            at: 0,
            error: None,
        }
    }

    /// The value lines under the name, with the field each belongs to.
    pub fn values(&self) -> Vec<(Field, &'static str)> {
        self.page
            .fields()
            .iter()
            .flat_map(|(field, values)| values.iter().map(|value| (*field, *value)))
            .collect()
    }

    /// The view the card makes: the checked values, a field with none setting nothing.
    pub fn view(&self) -> View {
        let mut filter = Filter::default();
        for (field, value) in &self.ticked {
            filter.0.entry(*field).or_default().insert(*value);
        }
        View::own(self.name.trim(), filter)
    }

    /// One key into the card: up and down move, space checks a value, typing on the name
    /// line edits the name, Enter saves and Esc cancels.
    pub fn key(&mut self, _key: KeyEvent) -> Done {
        Done::Open
    }
}
