//! What a command prints: the same data as text, or as one JSON value with `--json`.

use std::io::Write;

use serde_json::Value;

use crate::failure::Failure;

/// Says `line` on stderr now, as a warning of the reader's form, for a command that works
/// for a long time and tells what it found as it finds it. Like `main`, it drops a write
/// that fails: nowhere is left to say it.
pub fn warn_now(line: &str) {
    say(&warning_text(line));
}

/// One line on stderr. A write error has nowhere to be reported, so it is dropped.
pub fn say(line: &str) {
    let mut stderr = std::io::stderr().lock();
    writeln!(stderr, "{line}")
        .and_then(|()| stderr.flush())
        .ok();
}

/// `text` on stdout, flushed: the one place a result, help or an in-flight line is
/// written. The caller decides what a failed write means (a closed pipe).
pub fn print(text: impl AsRef<[u8]>) -> std::io::Result<()> {
    let mut stdout = std::io::stdout().lock();
    stdout.write_all(text.as_ref())?;
    stdout.flush()
}

/// One line of a long command's progress on stdout, as it happens. A closed pipe is an
/// end like any other: the final value says the same, so the write is dropped.
pub fn progress(line: &str) {
    print(format!("{line}\n")).ok();
}

/// A warning as stderr shows it: `! text` in the human form, `warning: text` otherwise.
pub fn warning_text(line: &str) -> String {
    let reader = crate::form::reader();
    match reader.form {
        crate::form::Form::Human => crate::ui::paint_with(
            reader.colour,
            crate::ui::Tone::Warning,
            &format!("! {line}"),
        ),
        crate::form::Form::Plain | crate::form::Form::Json => format!("warning: {line}"),
    }
}

/// A failure as stderr shows it, in the form of the reader. In the JSON form stdout also
/// carries it, as before (see `main`).
pub fn failure_text(failure: &Failure) -> String {
    let reader = crate::form::reader();
    match reader.form {
        crate::form::Form::Human => failure.human(reader.colour),
        crate::form::Form::Plain => failure.plain(),
        crate::form::Form::Json => failure.json_flat(),
    }
}

pub struct Output {
    text: Vec<String>,
    json: Value,
    /// A command that reports what it did and still fails, as a sync whose push was
    /// refused: the report is printed, then the failure, and the exit code is 1.
    failure: Option<Failure>,
    /// What went wrong beside the command's own work, such as a drive save at its
    /// boundary: one line each on stderr, with neither stdout nor the exit code changed.
    warnings: Vec<String>,
    /// The exit code when it is not 0 on success and 1 on failure, as `run` passing on
    /// its session's.
    code: Option<u8>,
    /// With these, `--json` prints one value per line, one for each, instead of `json`.
    json_lines: Option<Vec<Value>>,
    /// What the human form prints instead of `text`, which is the plain form. A command
    /// that has none prints its plain lines to the human too.
    human: Option<Vec<String>>,
}

impl Output {
    pub const fn new(text: Vec<String>, json: Value) -> Self {
        Self {
            text,
            json,
            failure: None,
            warnings: Vec::new(),
            code: None,
            json_lines: None,
            human: None,
        }
    }

    /// Adds the checkpoints of `rules check` after what it already says, as lines and as
    /// a `checkpoints` key of the JSON value. With none, the output is unchanged.
    pub fn add_checkpoints(&mut self, found: Vec<(String, Value)>) {
        if found.is_empty() {
            return;
        }
        let mut values = Vec::new();
        for (line, value) in found {
            self.text.push(line);
            values.push(value);
        }
        if let Value::Object(map) = &mut self.json {
            map.insert("checkpoints".to_owned(), Value::Array(values));
        }
    }

    /// Adds a line to the plain form and one to the human form, which must already exist.
    pub fn push_both(&mut self, plain: String, human: String) {
        self.text.push(plain);
        self.human.get_or_insert_with(Vec::new).push(human);
    }

    /// The lines of the human form (DEC-0041), styled by [`crate::ui`].
    #[must_use]
    pub fn with_human(self, lines: Vec<String>) -> Self {
        Self {
            human: Some(lines),
            ..self
        }
    }

    /// The lines of the human form, or the plain lines when there are none.
    pub fn human_lines(&self) -> &[String] {
        self.human.as_deref().unwrap_or(&self.text)
    }

    /// What stdout shows for a reader of this form.
    pub fn render(&self, form: crate::form::Form) -> String {
        match form {
            crate::form::Form::Json => self.json_line(),
            crate::form::Form::Human => match &self.human {
                Some(lines) => lines.iter().map(|line| format!("{line}\n")).collect(),
                None => self
                    .text
                    .iter()
                    .flat_map(|line| {
                        crate::ui::humanize(line)
                            .split('\n')
                            .map(str::to_owned)
                            .collect::<Vec<_>>()
                    })
                    .map(|line| format!("{line}\n"))
                    .collect(),
            },
            crate::form::Form::Plain => self.text(),
        }
    }

    #[must_use]
    pub fn with_code(self, code: u8) -> Self {
        Self {
            code: Some(code),
            ..self
        }
    }

    pub const fn code(&self) -> Option<u8> {
        self.code
    }

    /// With `--json`, print these values, one on each line, and nothing else.
    #[must_use]
    pub fn with_json_lines(self, lines: Vec<Value>) -> Self {
        Self {
            json_lines: Some(lines),
            ..self
        }
    }

    /// Adds a warning when there is one.
    pub fn warn_text(&mut self, line: Option<String>) {
        self.warnings.extend(line);
    }

    /// Adds a line for stderr.
    pub fn warn(&mut self, line: String) {
        self.warnings.push(line);
    }

    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    #[must_use]
    pub fn failed(self, failure: Failure) -> Self {
        Self {
            failure: Some(failure),
            ..self
        }
    }

    /// Adds a field to the JSON object.
    pub fn insert(&mut self, key: &str, value: Value) {
        if let Value::Object(map) = &mut self.json {
            map.insert(key.to_owned(), value);
        }
    }

    pub const fn failure(&self) -> Option<&Failure> {
        self.failure.as_ref()
    }

    /// Adds a line at the end of the text.
    pub fn push_line(&mut self, line: String) {
        self.text.push(line);
    }

    /// The text lines, without their newline.
    pub fn lines(&self) -> &[String] {
        &self.text
    }

    /// The JSON value, without the failure.
    pub const fn value(&self) -> &Value {
        &self.json
    }

    /// The text lines, each ended by a newline.
    pub fn text(&self) -> String {
        self.text.iter().map(|line| format!("{line}\n")).collect()
    }

    /// One JSON value on one line, holding the failure under `error` when there is one.
    pub fn json_line(&self) -> String {
        if let Some(lines) = &self.json_lines {
            return lines.iter().map(|value| format!("{value}\n")).collect();
        }
        let mut json = self.json.clone();
        if let (Some(failure), Value::Object(map)) = (&self.failure, &mut json) {
            map.insert("error".to_owned(), failure.json_value());
        }
        format!("{json}\n")
    }
}
