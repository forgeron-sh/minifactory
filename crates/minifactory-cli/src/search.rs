//! `search`: the entities whose title, body or name holds a text. It writes nothing.

use crate::failure::Failure;

/// One line of a field that holds the query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    /// Starting at 1.
    pub line: usize,
    pub text: String,
}

/// The query, or the failure that says why it can never match.
pub fn checked(query: &str) -> Result<&str, Failure> {
    Ok(query)
}

/// Each line of `text` that holds `query`, ignoring case.
pub fn hits(_query: &str, _text: &str) -> Vec<Hit> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(line: usize, text: &str) -> Hit {
        Hit {
            line,
            text: text.to_owned(),
        }
    }

    #[test]
    fn ascii_case_is_ignored_on_both_sides() {
        assert_eq!(hits("Store", "the store"), [hit(1, "the store")]);
        assert_eq!(hits("Store", "THE STORE"), [hit(1, "THE STORE")]);
        assert_eq!(hits("STORE", "a Store here"), [hit(1, "a Store here")]);
    }

    #[test]
    fn non_ascii_case_is_ignored() {
        assert_eq!(hits("étape", "UNE ÉTAPE"), [hit(1, "UNE ÉTAPE")]);
        assert_eq!(hits("ÉTAPE", "une étape"), [hit(1, "une étape")]);
    }

    #[test]
    fn a_match_in_the_middle_of_a_line_keeps_the_line_as_written() {
        assert_eq!(
            hits("ref", "  one Ref per entity, kept  "),
            [hit(1, "  one Ref per entity, kept  ")]
        );
    }

    #[test]
    fn two_lines_of_one_body_give_two_hits_in_order() {
        let body = "## Objective\n\nThe store keeps refs.\n\nA STORE is read.\n";
        assert_eq!(
            hits("store", body),
            [hit(3, "The store keeps refs."), hit(5, "A STORE is read.")]
        );
    }

    #[test]
    fn the_first_and_the_last_line_of_a_body() {
        assert_eq!(
            hits("needle", "needle first\nnone\nnone"),
            [hit(1, "needle first")]
        );
        assert_eq!(
            hits("needle", "none\nnone\nlast needle"),
            [hit(3, "last needle")]
        );
        assert_eq!(
            hits("needle", "none\nnone\nlast needle\n"),
            [hit(3, "last needle")]
        );
    }

    #[test]
    fn no_match_gives_no_hit() {
        assert!(hits("needle", "a haystack\nof lines\n").is_empty());
        assert!(hits("needle", "").is_empty());
    }

    #[test]
    fn each_refused_query_names_itself_and_its_reason() {
        for (query, reason) in [
            ("", "empty"),
            ("   ", "whitespace"),
            (" \t ", "whitespace"),
            ("a\nb", "line break"),
            ("a\rb", "line break"),
        ] {
            let failure = checked(query).err().map(|failure| failure.to_string());
            let Some(line) = failure else {
                panic!("{query:?} is accepted");
            };
            assert!(line.contains(reason), "{query:?}: {line}");
            // A failure is one line: its runs of whitespace are one space.
            let named = format!("{query:?}")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            assert!(line.contains(&named), "{query:?}: {line}");
            assert_eq!(line.lines().count(), 1, "{query:?}: {line}");
        }
        assert_eq!(checked("store").ok(), Some("store"));
        assert_eq!(checked(" a store ").ok(), Some(" a store "));
    }
}
