//! The commands and their options.

use clap::{Parser, Subcommand, ValueEnum};
use minifactory_model::EntityKind;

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
    /// List the entities of one type.
    List {
        #[arg(value_name = "TYPE")]
        kind: Kind,
        /// Keep only the entities in one state: state=<state>.
        #[arg(long = "where", value_name = "FILTER")]
        filter: Option<String>,
    },
    /// Show one entity: its snapshot, its body and the entities it links to.
    Show {
        #[arg(value_name = "ID")]
        id: String,
    },
    /// The events of one entity, or of every entity, oldest first.
    Log {
        #[arg(value_name = "ID")]
        id: Option<String>,
    },
    /// A mission, its milestones in order and its fix items by round.
    Board {
        #[arg(value_name = "MIS-ID")]
        id: String,
    },
    /// What waits on a human, oldest first.
    Inbox,
    /// Fetch from the authority, then push to it.
    Sync,
}

/// The types `list` takes, by the plural of their folder.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Kind {
    Missions,
    Milestones,
    Fixes,
    Decisions,
    Drives,
}

impl Kind {
    pub const fn entity(self) -> EntityKind {
        match self {
            Kind::Missions => EntityKind::Mission,
            Kind::Milestones => EntityKind::Milestone,
            Kind::Fixes => EntityKind::Fix,
            Kind::Decisions => EntityKind::Decision,
            Kind::Drives => EntityKind::Drive,
        }
    }
}
