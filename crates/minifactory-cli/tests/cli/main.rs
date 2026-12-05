//! The binary's end-to-end tests, in one binary so the helpers are shared. Each runs the
//! compiled `minifactory` in a repository of its own.

#[cfg(test)]
mod abandon;
#[cfg(test)]
mod agents;
#[cfg(test)]
mod boundary;
#[cfg(test)]
mod caps;
#[cfg(test)]
#[path = "../support/mod.rs"]
mod support;
// Its checks are shell scripts.
#[cfg(test)]
mod check_mission;
#[cfg(test)]
#[cfg(unix)]
mod checks;
#[cfg(test)]
mod clean;
#[cfg(test)]
mod coder;
#[cfg(test)]
mod common;
#[cfg(test)]
mod create;
#[cfg(test)]
mod decision_template;
#[cfg(test)]
mod diff;
#[cfg(test)]
mod drive;
#[cfg(test)]
mod errors;
#[cfg(test)]
mod exit_codes;
#[cfg(test)]
mod export_import;
#[cfg(test)]
mod flow;
#[cfg(test)]
mod forms;
#[cfg(test)]
mod forms_commands;
// Through the fake agent of `run`.
#[cfg(test)]
#[cfg(unix)]
mod held;
#[cfg(test)]
mod help;
#[cfg(test)]
mod init;
#[cfg(test)]
mod initiatives;
#[cfg(test)]
mod instructions;
#[cfg(test)]
mod logs;
#[cfg(test)]
mod marker;
#[cfg(test)]
mod status;
// Its checks are shell scripts.
#[cfg(test)]
#[cfg(unix)]
mod merge;
#[cfg(test)]
#[cfg(unix)]
mod merge_round;
#[cfg(test)]
mod note_import;
#[cfg(test)]
mod notebook;
#[cfg(test)]
mod notes;
// Through a fake agent.
#[cfg(test)]
#[cfg(unix)]
mod orchestrate;
// Through a fake agent.
#[cfg(test)]
#[cfg(unix)]
mod orchestrate_queue;
#[cfg(test)]
#[cfg(unix)]
mod orchestrate_steward;
#[cfg(test)]
mod overview;
#[cfg(test)]
mod pipe;
#[cfg(test)]
mod project_add;
#[cfg(test)]
mod questions;
#[cfg(test)]
mod race;
#[cfg(test)]
mod read;
#[cfg(test)]
mod review;
#[cfg(test)]
mod roles;
#[cfg(test)]
mod rules;
#[cfg(test)]
#[cfg(unix)]
mod run_missions;
// The fake agent is a shell script.
#[cfg(test)]
#[cfg(unix)]
mod run;
// Through an agent script of its own.
#[cfg(test)]
#[cfg(unix)]
mod run_detached;
// Through the fake agent of `run`.
#[cfg(test)]
#[cfg(unix)]
mod run_sessions;
// On a pseudo-terminal, through the fake agent of `orchestrate`.
#[cfg(test)]
#[cfg(unix)]
mod run_screen;
// Through an agent script of its own that tells a resume from a fresh launch.
#[cfg(test)]
#[cfg(unix)]
mod run_questions;
#[cfg(test)]
#[cfg(unix)]
mod run_resume;
#[cfg(test)]
mod search;
#[cfg(test)]
mod sessions;
#[cfg(test)]
mod steward;
#[cfg(test)]
mod view;
#[cfg(test)]
mod worktree;
