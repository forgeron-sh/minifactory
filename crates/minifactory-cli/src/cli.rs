//! The commands and their options.

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(
    name = "minifactory",
    version,
    about = "Missions, milestones, fix items and decisions, kept in git refs.",
    arg_required_else_help = true
)]
pub struct Cli {
    /// Print one JSON value instead of text.
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Record the authority remote in this repository's git config.
    Init {
        /// The name of a configured remote; `origin` when it exists and none is given.
        #[arg(long, value_name = "REMOTE", allow_hyphen_values = true)]
        authority: Option<String>,
    },
}
