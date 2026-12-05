//! The code rules of a repository's `CLAUDE.md`, read once into conventions (DEC-0070).
//! The text is a convention of its own: a heading `## Code rules` followed by one bullet
//! per rule, a bullet continuing on indented lines. Anything else in the file is not read.

use super::{ArchitectureDraft, Content, Convention, ConventionSource, Draft, Enforcer, EntryId};

const HEADING: &str = "## Code rules";

/// One add draft per code rule, numbered from `CNV-{first}`. The enforcer is `review`:
/// which rules a lint or a check holds is for a decision to say, not for a guess here.
pub fn conventions_from(text: &str, first: u32) -> Vec<ArchitectureDraft> {
    let mut rules: Vec<String> = Vec::new();
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with("## ") {
            inside = line.trim_end() == HEADING;
            continue;
        }
        if !inside {
            continue;
        }
        if let Some(rule) = line.strip_prefix("- ") {
            rules.push(rule.trim().to_owned());
        } else if line.starts_with(' ') && !line.trim().is_empty() {
            if let Some(last) = rules.last_mut() {
                last.push(' ');
                last.push_str(line.trim());
            }
        }
    }
    rules
        .into_iter()
        .zip(first..)
        .map(|(rule, number)| Draft::Add {
            content: Content::Convention(Convention {
                id: EntryId::Convention(number),
                rule,
                source: ConventionSource::ClaudeMd,
                enforcer: Enforcer::Review,
                paths: Vec::new(),
                broken: 0,
                key: None,
            }),
            citations: Vec::new(),
        })
        .collect()
}

#[cfg(test)]
mod tests;
