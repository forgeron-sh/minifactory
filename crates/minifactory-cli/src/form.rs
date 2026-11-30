//! The reader of this run (DEC-0041): the human, an agent or a pipe, or a script. Decided
//! once, at start, from the options and the environment; every command prints through it.

use std::io::IsTerminal;
use std::sync::OnceLock;

use crate::actor::ROLE_VAR;

/// Forces a form in tests, so the human form can be checked without a terminal. It is a
/// test hook: it is not in `--help` and not in the guide.
pub const FORM_VAR: &str = "MINIFACTORY_FORM";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Human,
    Plain,
    Json,
}

/// The environment the form is chosen from, as plain values so the choice can be tested.
#[derive(Debug, Clone, Copy, Default)]
pub struct Env<'a> {
    pub json: bool,
    pub hook: Option<&'a str>,
    pub stdout_is_terminal: bool,
    pub role_set: bool,
    pub no_color: Option<&'a str>,
    pub term: Option<&'a str>,
}

/// The form of a run: JSON with `--json`; else what the test hook names; else human on a
/// terminal with no role marker, and plain otherwise.
pub fn choose(env: &Env<'_>) -> Form {
    if env.json {
        return Form::Json;
    }
    match env.hook {
        Some("human") => return Form::Human,
        Some("plain") => return Form::Plain,
        Some("json") => return Form::Json,
        // An unknown value is no hook: the reader is detected as usual.
        Some(_) | None => {}
    }
    if env.stdout_is_terminal && !env.role_set {
        Form::Human
    } else {
        Form::Plain
    }
}

/// Whether the human form may use colour: never for another form, with `NO_COLOR` set to
/// anything non-empty, or on a `dumb` terminal.
pub fn colour(form: Form, env: &Env<'_>) -> bool {
    match form {
        Form::Human => env.no_color.is_none_or(str::is_empty) && env.term != Some("dumb"),
        Form::Plain | Form::Json => false,
    }
}

/// The reader of this process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reader {
    pub form: Form,
    pub colour: bool,
}

static READER: OnceLock<Reader> = OnceLock::new();

/// Decides the reader from the process environment, once. A second call keeps the first.
pub fn init(json: bool) -> Reader {
    let hook = std::env::var(FORM_VAR).ok();
    let no_color = std::env::var("NO_COLOR").ok();
    let term = std::env::var("TERM").ok();
    let env = Env {
        json,
        hook: hook.as_deref(),
        stdout_is_terminal: std::io::stdout().is_terminal(),
        role_set: std::env::var_os(ROLE_VAR).is_some(),
        no_color: no_color.as_deref(),
        term: term.as_deref(),
    };
    let form = choose(&env);
    *READER.get_or_init(|| Reader {
        form,
        colour: colour(form, &env),
    })
}

/// The reader, plain without colour before `init` (unit tests, library-like uses).
pub fn reader() -> Reader {
    READER.get().copied().unwrap_or(Reader {
        form: Form::Plain,
        colour: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env() -> Env<'static> {
        Env::default()
    }

    #[test]
    fn json_wins_over_everything() {
        let env = Env {
            json: true,
            hook: Some("human"),
            stdout_is_terminal: true,
            ..env()
        };
        assert_eq!(choose(&env), Form::Json);
    }

    #[test]
    fn a_terminal_without_a_role_is_human() {
        let env = Env {
            stdout_is_terminal: true,
            ..env()
        };
        assert_eq!(choose(&env), Form::Human);
    }

    #[test]
    fn a_pipe_is_plain() {
        assert_eq!(choose(&env()), Form::Plain);
    }

    #[test]
    fn a_role_marker_makes_a_terminal_plain() {
        let env = Env {
            stdout_is_terminal: true,
            role_set: true,
            ..env()
        };
        assert_eq!(choose(&env), Form::Plain);
    }

    #[test]
    fn the_test_hook_forces_each_form() {
        for (hook, form) in [
            ("human", Form::Human),
            ("plain", Form::Plain),
            ("json", Form::Json),
        ] {
            for terminal in [true, false] {
                let env = Env {
                    hook: Some(hook),
                    stdout_is_terminal: terminal,
                    role_set: terminal,
                    ..env()
                };
                assert_eq!(choose(&env), form, "{hook} {terminal}");
            }
        }
    }

    #[test]
    fn an_unknown_hook_value_is_ignored() {
        let env = Env {
            hook: Some("fancy"),
            stdout_is_terminal: true,
            ..env()
        };
        assert_eq!(choose(&env), Form::Human);
    }

    #[test]
    fn colour_is_for_the_human_form_only() {
        assert!(colour(Form::Human, &env()));
        assert!(!colour(Form::Plain, &env()));
        assert!(!colour(Form::Json, &env()));
    }

    #[test]
    fn a_non_empty_no_color_or_a_dumb_terminal_turns_colour_off() {
        for no_color in ["1", "0", "yes", "x"] {
            let env = Env {
                no_color: Some(no_color),
                ..env()
            };
            assert!(!colour(Form::Human, &env), "{no_color}");
        }
        let dumb = Env {
            term: Some("dumb"),
            ..env()
        };
        assert!(!colour(Form::Human, &dumb));
    }

    #[test]
    fn an_empty_no_color_and_another_terminal_keep_colour() {
        let env = Env {
            no_color: Some(""),
            term: Some("xterm-256color"),
            ..env()
        };
        assert!(colour(Form::Human, &env));
    }
}
