//! The `transcript` source: the human's messages to agents, read from Claude Code's
//! local transcripts (one JSON object per line).
//!
//! Only `user` entries whose content is the human's own text are kept: tool results are
//! not the human's. Inside a message, fenced blocks, diff lines and any run of
//! [`PASTE_LINES`] or more consecutive lines are taken for pasted material and removed,
//! so what stays is the sentences the human wrote.

use minifactory_model::event::registry::TRANSCRIPT_MESSAGE;
use minifactory_model::event::time::{format_rfc3339, parse_rfc3339};
use minifactory_model::event::{Actor, Envelope, Ulid};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::Event;
use crate::source::Adapter;

/// A paragraph this long is a paste: a person's sentences rarely run that many lines
/// without a blank one.
pub const PASTE_LINES: usize = 6;

pub struct TranscriptAdapter;

impl Adapter for TranscriptAdapter {
    fn parse(&self, input: &[u8]) -> Result<Vec<Event>, String> {
        let text = std::str::from_utf8(input).map_err(|err| format!("not UTF-8: {err}"))?;
        let mut events = Vec::new();
        for (index, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let entry: Value = serde_json::from_str(line)
                .map_err(|err| format!("line {}: not a transcript entry: {err}", index + 1))?;
            if let Some(event) = event_of(&entry, index + 1)? {
                events.push(event);
            }
        }
        Ok(events)
    }
}

fn event_of(entry: &Value, line: usize) -> Result<Option<Event>, String> {
    if entry.get("type").and_then(Value::as_str) != Some("user")
        || ["isMeta", "isSidechain"]
            .iter()
            .any(|flag| entry.get(*flag).and_then(Value::as_bool) == Some(true))
    {
        return Ok(None);
    }
    let Some(raw) = human_text(entry.pointer("/message/content")) else {
        return Ok(None);
    };
    // Slash commands and their output are recorded as user entries but are not sentences.
    if raw.trim_start().starts_with("<command-") || raw.trim_start().starts_with("<local-command-")
    {
        return Ok(None);
    }
    let (text, stripped) = strip_pasted(&raw);
    if text.is_empty() {
        return Ok(None);
    }
    let session = entry.get("sessionId").and_then(Value::as_str);
    let key = entry
        .get("uuid")
        .and_then(Value::as_str)
        .map_or_else(|| format!("line {line}"), str::to_owned);
    let timestamp = entry
        .get("timestamp")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("line {line}: a user entry has no timestamp"))?;
    let ms = parse_rfc3339(timestamp)
        .ok_or_else(|| format!("line {line}: {timestamp:?} is not an RFC 3339 time"))?;
    let digest = Sha256::digest(format!("{}\n{key}", session.unwrap_or("")).as_bytes());
    let mut random = [0_u8; 16];
    random[6..].copy_from_slice(digest.get(..10).ok_or("a short digest")?);
    let id = Ulid::from_parts(
        u64::try_from(ms).map_err(|_| format!("line {line}: before 1970"))?,
        u128::from_be_bytes(random),
    );
    let mut event: Event = Envelope::new(id, "", TRANSCRIPT_MESSAGE, &format_rfc3339(ms));
    event.session = session.map(str::to_owned);
    event.actor = Some(Actor::Human);
    event.data = Some(json!({ "text": text, "stripped": stripped }));
    Ok(Some(event))
}

/// The text blocks of a message's content, or `None` when it holds none (a tool result).
fn human_text(content: Option<&Value>) -> Option<String> {
    match content? {
        Value::String(text) => Some(text.clone()),
        Value::Array(blocks) => {
            let parts: Vec<&str> = blocks
                .iter()
                .filter(|block| block.get("type").and_then(Value::as_str) == Some("text"))
                .filter_map(|block| block.get("text").and_then(Value::as_str))
                .collect();
            (!parts.is_empty()).then(|| parts.join("\n\n"))
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::Object(_) => None,
    }
}

/// `text` without its pasted blocks, and how many were removed.
pub fn strip_pasted(text: &str) -> (String, u32) {
    let mut kept: Vec<String> = Vec::new();
    let mut stripped = 0;
    let mut in_fence = false;
    let mut paragraph: Vec<&str> = Vec::new();
    let flush = |paragraph: &mut Vec<&str>, kept: &mut Vec<String>, stripped: &mut u32| {
        if paragraph.len() >= PASTE_LINES {
            *stripped += 1;
            // A line that introduces the paste ("Here is the log:") is the human's.
            if let Some(intro) = paragraph.first().filter(|line| line.ends_with(':')) {
                kept.push((*intro).to_owned());
            }
        } else if !paragraph.is_empty() {
            kept.push(paragraph.join("\n"));
        }
        paragraph.clear();
    };
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            if !in_fence {
                flush(&mut paragraph, &mut kept, &mut stripped);
                stripped += 1;
            }
            in_fence = !in_fence;
        } else if in_fence {
        } else if line.trim().is_empty() {
            flush(&mut paragraph, &mut kept, &mut stripped);
        } else if is_diff_line(line) {
            // A diff line is not kept; the sentences around it stay in their paragraph.
        } else {
            paragraph.push(line);
        }
    }
    flush(&mut paragraph, &mut kept, &mut stripped);
    (kept.join("\n\n"), stripped)
}

fn is_diff_line(line: &str) -> bool {
    // Indented lines are code or output, not a sentence.
    if line.starts_with([' ', '\t']) {
        return true;
    }
    let changed = line
        .strip_prefix(['+', '-'])
        .is_some_and(|rest| rest.chars().next().is_some_and(|c| !c.is_whitespace()));
    let index_line = line.strip_prefix("index ").is_some_and(|rest| {
        rest.split_once("..").is_some_and(|(from, _)| {
            !from.is_empty() && from.chars().all(|c| c.is_ascii_hexdigit())
        })
    });
    changed || index_line || line.starts_with("diff --git ") || line.starts_with("@@ ")
}
