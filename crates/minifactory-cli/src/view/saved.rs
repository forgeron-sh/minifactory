//! The human's own views, kept per user in `views.toml` next to `agent.toml` (DEC-0061).
//! The file is read at the start and written whole after each save or delete, through a
//! temporary file renamed over it, so a crash never leaves half a file.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use minifactory_store::Store;
use toml::Value;

use super::views::{Filter, View, ViewPage};
use crate::overview::projects::path_of;

/// The file name, beside `agent.toml`.
pub const FILE: &str = "views.toml";

/// The location from this process's environment.
pub fn path() -> Result<PathBuf, String> {
    path_of(FILE).map_err(|failure| failure.to_string())
}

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
            refusal: Some(format!(
                "cannot place {FILE}: no configuration directory here"
            )),
            ..Self::default()
        }
    }

    /// Views that live in memory only, for a test of the screen.
    #[cfg(test)]
    pub fn in_memory() -> Self {
        Self::default()
    }

    /// The views of the file at `file`, as they are read at the start. `store` is the
    /// repository the view opened: a file inside its working tree is neither read nor
    /// written, since a session could write it (DEC-0033).
    pub fn open(file: Result<PathBuf, String>, store: Option<&Store>) -> Self {
        let file = match file {
            Ok(file) => file,
            Err(why) => return Self::refused(None, format!("cannot place {FILE}: {why}")),
        };
        if let Some(store) = store
            && let Err(failure) = crate::run::refuse_inside_tree(
                store,
                &file,
                &format!("cannot use {}", file.display()),
            )
        {
            return Self::refused(None, failure.to_string());
        }
        Self::read(file)
    }

    fn refused(file: Option<PathBuf>, line: String) -> Self {
        Self {
            file,
            own: BTreeMap::new(),
            refusal: Some(line.clone()),
            note: Some(line),
        }
    }

    fn read(file: PathBuf) -> Self {
        let what = format!("cannot use {}", file.display());
        match std::fs::read_to_string(&file) {
            Ok(text) => match parse(&text) {
                Ok(own) => Self {
                    file: Some(file),
                    own,
                    refusal: None,
                    note: None,
                },
                // Never rewritten: the file is the human's, and it is refused whole.
                Err(why) => Self::refused(None, format!("{what}: {why}")),
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Self {
                file: Some(file),
                ..Self::default()
            },
            Err(err) => Self::refused(None, format!("{what}: {err}")),
        }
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

    /// Adds `view` to `page`, or replaces the human's view at `index`, and writes the file.
    /// Returns the index the view has among the human's. Nothing changes when the write
    /// fails.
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

    /// Removes the human's view at `index` of `page`, and writes the file.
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
        // With no file and no refusal the views live in memory only, as in a test.
        if let Some(file) = &self.file {
            write_whole(file, &render(&own))
                .map_err(|err| format!("cannot write {}: {err}", file.display()))?;
        }
        self.own = own;
        Ok(())
    }
}

/// `text` in the file at `file`, through a temporary file of the same folder renamed
/// over it: the rename is atomic on Linux, macOS and Windows.
pub(super) fn write_whole(file: &Path, text: &str) -> std::io::Result<()> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut temporary = file.as_os_str().to_owned();
    temporary.push(".tmp");
    let temporary = PathBuf::from(temporary);
    std::fs::write(&temporary, text)?;
    std::fs::rename(&temporary, file).inspect_err(|_| {
        // A leftover temporary file is no use to anyone.
        std::fs::remove_file(&temporary).ok();
    })
}

/// The file's text for `own`, in DEC-0061's format: one `[[views]]` per view.
pub fn render(own: &BTreeMap<ViewPage, Vec<View>>) -> String {
    let mut entries = Vec::new();
    for page in ViewPage::ALL {
        for view in own.get(&page).map_or(&[][..], Vec::as_slice) {
            let sets: Vec<String> = page
                .fields()
                .iter()
                .filter_map(|(field, values)| {
                    let chosen = view.filter.0.get(field)?;
                    let listed: Vec<String> = values
                        .iter()
                        .filter(|value| chosen.contains(*value))
                        .map(|value| format!("\"{value}\""))
                        .collect();
                    (!listed.is_empty())
                        .then(|| format!("{} = [{}]", field.key(), listed.join(", ")))
                })
                .collect();
            let filter = if sets.is_empty() {
                "{}".to_owned()
            } else {
                format!("{{ {} }}", sets.join(", "))
            };
            entries.push(format!(
                "[[views]]\npage = \"{}\"\nname = {}\nfilter = {filter}\n",
                page.key(),
                Value::String(view.name.clone())
            ));
        }
    }
    entries.join("\n")
}

/// The pages a file may still name that the view no longer has.
const RETIRED_PAGES: [&str; 3] = ["notes", "notebooks", "questions"];

/// The views `text` holds, or why the whole file is refused: the first entry at fault.
pub fn parse(text: &str) -> Result<BTreeMap<ViewPage, Vec<View>>, String> {
    let table: toml::Table = text
        .parse()
        .map_err(|err: toml::de::Error| format!("is not valid TOML: {err}"))?;
    if let Some(key) = table.keys().find(|key| key.as_str() != "views") {
        return Err(format!("unknown key {key:?}, only views is read"));
    }
    let entries = match table.get("views") {
        None => &[][..],
        Some(Value::Array(entries)) => entries,
        Some(_) => return Err("views must be an array of tables".to_owned()),
    };
    let mut own: BTreeMap<ViewPage, Vec<View>> = BTreeMap::new();
    for (index, entry) in entries.iter().enumerate() {
        let number = index + 1;
        let fault = |why: String| format!("view {number}: {why}");
        let Value::Table(entry) = entry else {
            return Err(fault("each view is a table".to_owned()));
        };
        if let Some(key) = entry
            .keys()
            .find(|key| !matches!(key.as_str(), "page" | "name" | "filter"))
        {
            return Err(fault(format!(
                "unknown key {key:?}, only page, name and filter are read"
            )));
        }
        let text_of = |key: &str| match entry.get(key) {
            Some(Value::String(text)) => Ok(text.as_str()),
            Some(_) => Err(fault(format!("{key} must be a string"))),
            None => Err(fault(format!("{key} is required"))),
        };
        let word = text_of("page")?;
        // The pages DEC-0076 removed: their views are dropped, not refused, so the human's
        // views of the other pages still load, and the next save leaves them out.
        if RETIRED_PAGES.contains(&word) {
            continue;
        }
        let page = ViewPage::parse(word).ok_or_else(|| {
            let known: Vec<&str> = ViewPage::ALL.iter().map(|page| page.key()).collect();
            fault(format!(
                "unknown page {word:?}, the pages are {}",
                known.join(", ")
            ))
        })?;
        let name = text_of("name")?.trim();
        if name.is_empty() {
            return Err(fault("name is empty".to_owned()));
        }
        let filter = match entry.get("filter") {
            None => Filter::default(),
            Some(Value::Table(sets)) => filter_of(page, sets).map_err(fault)?,
            Some(_) => return Err(fault("filter must be a table".to_owned())),
        };
        own.entry(page)
            .or_default()
            .push(View::own(name.to_owned(), filter));
    }
    Ok(own)
}

/// The filter of `page` that `sets` names, or the first field or value it does not know.
fn filter_of(page: ViewPage, sets: &toml::Table) -> Result<Filter, String> {
    let mut filter = Filter::default();
    for (key, value) in sets {
        // A mission has no lane (DEC-0085): a view that filtered on it keeps its other fields.
        if page == ViewPage::Missions && key == "lane" {
            continue;
        }
        let Some((field, values)) = page
            .fields()
            .iter()
            .find(|(field, _)| field.key() == key.as_str())
        else {
            let known: Vec<&str> = page.fields().iter().map(|(field, _)| field.key()).collect();
            return Err(format!(
                "unknown field {key:?} for {}, its fields are {}",
                page.key(),
                known.join(", ")
            ));
        };
        let Value::Array(items) = value else {
            return Err(format!("{key} must be an array of strings"));
        };
        let mut chosen = std::collections::BTreeSet::new();
        for item in items {
            let Value::String(word) = item else {
                return Err(format!("{key} must be an array of strings"));
            };
            let Some(known) = values.iter().find(|known| **known == word.as_str()) else {
                return Err(format!(
                    "unknown value {word:?} for {key} of {}, its values are {}",
                    page.key(),
                    values.join(", ")
                ));
            };
            chosen.insert(*known);
        }
        if !chosen.is_empty() {
            filter.0.insert(*field, chosen);
        }
    }
    Ok(filter)
}
