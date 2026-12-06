//! The server's tests, in one binary so the fixtures are shared.

#[cfg(test)]
mod architecture;
#[cfg(test)]
mod backup;
#[cfg(test)]
mod bench;
#[cfg(test)]
mod binary;
#[cfg(test)]
mod checks;
#[cfg(test)]
mod common;
#[cfg(test)]
mod deliveries;
#[cfg(test)]
mod dispatch;
#[cfg(test)]
mod drive_export;
#[cfg(test)]
mod drive_restore;
#[cfg(test)]
mod failures;
#[cfg(test)]
mod files;
#[cfg(test)]
mod github;
#[cfg(test)]
mod http;
#[cfg(test)]
mod import;
#[cfg(test)]
mod jobs;
#[cfg(test)]
mod judge;
#[cfg(test)]
mod mcp;
#[cfg(test)]
mod merge;
#[cfg(test)]
mod pages;
#[cfg(test)]
mod pitches;
#[cfg(test)]
mod plans;
#[cfg(test)]
mod product;
#[cfg(test)]
mod questions;
#[cfg(test)]
mod research;
#[cfg(test)]
mod research_changes;
#[cfg(test)]
mod settings;
#[cfg(test)]
mod sweep;
#[cfg(test)]
mod sync;
#[cfg(test)]
mod ticket_follow;
#[cfg(test)]
mod ticket_recommend;
#[cfg(test)]
mod tickets;
#[cfg(test)]
mod tokens;
#[cfg(test)]
mod triage_job;
#[cfg(test)]
mod triage_pack;
#[cfg(test)]
mod triage_queue;
#[cfg(test)]
mod warehouse;
#[cfg(test)]
mod workspace;
#[cfg(test)]
mod writer;
