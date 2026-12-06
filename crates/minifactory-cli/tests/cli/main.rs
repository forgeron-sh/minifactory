//! The binary's end-to-end tests, in one binary so the helpers are shared. Each runs the
//! compiled `minifactory` in a repository of its own.

#[cfg(test)]
mod abandon;
#[cfg(test)]
mod agents;
#[cfg(test)]
mod bench;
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
mod close;
#[cfg(test)]
mod coder;
#[cfg(test)]
mod coder_push;
#[cfg(test)]
mod common;
#[cfg(test)]
mod contradict;
#[cfg(test)]
mod create;
#[cfg(test)]
mod decision_template;
#[cfg(test)]
mod deliveries;
#[cfg(test)]
mod diff;
#[cfg(test)]
mod doctor;
#[cfg(test)]
mod drive;
#[cfg(test)]
mod errors;
#[cfg(test)]
mod exit_codes;
#[cfg(test)]
mod export_import;
#[cfg(test)]
mod finish;
#[cfg(test)]
mod flow;
#[cfg(test)]
mod forms;
#[cfg(test)]
mod forms_commands;
#[cfg(test)]
mod help;
#[cfg(test)]
mod init;
#[cfg(test)]
mod instructions;
#[cfg(test)]
mod logs;
#[cfg(test)]
mod marker;
#[cfg(test)]
mod overview;
#[cfg(test)]
mod pipe;
#[cfg(test)]
mod pitches;
#[cfg(test)]
mod project_add;
#[cfg(test)]
mod questions;
#[cfg(test)]
mod race;
#[cfg(test)]
mod read;
#[cfg(test)]
mod replay;
#[cfg(test)]
mod research;
#[cfg(test)]
mod review;
mod roles;
#[cfg(test)]
mod rules;
#[cfg(test)]
mod run_request;
#[cfg(test)]
mod search;
#[cfg(test)]
mod sessions;
#[cfg(test)]
mod settings;
#[cfg(test)]
mod start;
#[cfg(test)]
mod status;
#[cfg(test)]
mod tickets;
#[cfg(test)]
mod view;
#[cfg(test)]
mod watch;
#[cfg(test)]
mod worktree;
