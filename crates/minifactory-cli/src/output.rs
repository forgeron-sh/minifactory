//! What a command prints: the same data as text, or as one JSON value with `--json`.

use serde_json::Value;

pub struct Output {
    text: Vec<String>,
    json: Value,
}

impl Output {
    pub const fn new(text: Vec<String>, json: Value) -> Self {
        Self { text, json }
    }

    /// The text lines, each ended by a newline.
    pub fn text(&self) -> String {
        self.text.iter().map(|line| format!("{line}\n")).collect()
    }

    /// One JSON value on one line.
    pub fn json_line(&self) -> String {
        format!("{}\n", self.json)
    }
}
