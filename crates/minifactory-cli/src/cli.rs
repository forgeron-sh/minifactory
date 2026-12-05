//! The commands and their options.

use std::num::NonZeroU64;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use minifactory_model::{EntityKind, Layout, Resolution, Role, Scope};

#[derive(Debug, Parser)]
#[command(
    name = "minifactory",
    version,
    about = "Missions, milestones, fix items and decisions, kept in git refs."
)]
pub struct Cli {
    /// Print one JSON value instead of text.
    #[arg(long, global = true)]
    pub json: bool,

    /// None opens the view on a terminal, else prints the help (DEC-0098).
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Set up this repository for Minifactory: exclude /.minifactory/ from the code, write
    /// .minifactory/rules.toml when it is missing, and create the project drive on the
    /// project's server.
    Init,
    /// Connect this repository to a project of a Minifactory server (DEC-0109).
    Project {
        #[command(subcommand)]
        command: ProjectCommand,
    },
    /// Keep the token for a server in the system's credential store, read from stdin.
    Login {
        /// The server, `http(s)://host[:port]`.
        #[arg(value_name = "URL")]
        url: String,
    },
    /// List the entities of one type. With --json, one JSON object per line.
    List {
        #[arg(value_name = "TYPE")]
        kind: Kind,
        /// Keep only the entities in this state.
        #[arg(long, value_name = "STATE")]
        state: Option<String>,
        /// Keep only the entities linked to this mission: its milestones, fix items,
        /// sessions and questions.
        #[arg(long, value_name = "MIS-ID")]
        mission: Option<String>,
    },
    /// Show one entity: its snapshot, its body and the entities it links to. For a mission,
    /// its milestones in order, its fix items by round, its sessions and its questions.
    Show {
        #[arg(value_name = "ID")]
        id: String,
    },
    /// The entities whose title, body or name holds a text, ignoring case.
    Search {
        /// A literal text of one line.
        #[arg(value_name = "TEXT", allow_hyphen_values = true)]
        text: String,
        /// Search only the entities of one type.
        #[arg(long = "type", value_name = "TYPE")]
        kind: Option<Kind>,
    },
    /// What changed between two saves of a drive, file by file and line by line.
    Diff {
        #[arg(value_name = "DRV-ID")]
        id: String,
        /// The save compared from: 0 is the content before the first save. The save
        /// before --to by default.
        #[arg(long, value_name = "N")]
        from: Option<usize>,
        /// The save compared to. The last save by default.
        #[arg(long, value_name = "N")]
        to: Option<usize>,
    },
    /// The notes of the archive drive named notebook, from its last save: the open ones,
    /// or those a mission's touches match. Notes written with `minifactory note` are
    /// read with `minifactory notes`.
    Notebook {
        /// Only the notes whose file matches one of this mission's touches.
        #[arg(long = "for", value_name = "MIS-ID")]
        mission: Option<String>,
        /// Fixed and obsolete notes too.
        #[arg(long)]
        all: bool,
    },
    /// The notes of every type (debt, defect, risk, note, trap, alert), with filters: the
    /// live ones by default.
    Notes(NotesArgs),
    /// The events of one entity, or of every entity, oldest first.
    Log {
        #[arg(value_name = "ID")]
        id: Option<String>,
    },
    /// The last lines of a session's log, or of the latest session of a mission: what the
    /// agent wrote on stdout and stderr, kept on this machine.
    Logs {
        #[arg(value_name = "ID")]
        id: String,
        /// How many lines to print.
        #[arg(short = 'n', long = "lines", value_name = "N", default_value_t = 10)]
        lines: usize,
        /// Keep printing what is appended, until the session has ended.
        #[arg(short = 'f', long)]
        follow: bool,
    },
    /// Write AGENTS.md at the root of the working tree from the accepted decisions. `agents
    /// list` prints each agent with its kind, trigger, model and last run; `agents <name>
    /// --help` says what one is for.
    Agents {
        /// Write nothing; exit 1 when AGENTS.md is missing or differs from what would be
        /// written.
        #[arg(long)]
        check: bool,
        /// `list`, or the name of an agent and what to ask of it.
        #[arg(
            value_name = "WORDS",
            trailing_var_arg = true,
            allow_hyphen_values = true
        )]
        words: Vec<String>,
    },
    /// What waits on a human, oldest first, then one line counting what runs and what is
    /// queued, with the command that opens the view.
    Status,
    /// A full-screen view of the project, where one key acts on the selected item once you
    /// confirm it: Home, Inbox, Initiatives, Missions, Sessions, Drives, Notes, Decisions,
    /// Questions, Project, and Settings on `,`. `minifactory` alone opens it in a configured
    /// project, a repository where `minifactory init` ran. It needs a terminal. With --all,
    /// one read-only line per project of projects.toml, in the user's configuration
    /// directory ($XDG_CONFIG_HOME/minifactory, else $HOME/.config/minifactory;
    /// %APPDATA%\minifactory on Windows): what runs, what waits on you, what is queued, from
    /// any directory. Enter opens a project's view, which only reads. Without a terminal, or
    /// with --json, it prints the lines once.
    View {
        /// Bind no act key: the view only reads.
        #[arg(long, conflicts_with = "all")]
        read_only: bool,
        /// The view of every project of projects.toml.
        #[arg(long)]
        all: bool,
    },
    /// Answer an open question, blocking or not. A human gate.
    Answer {
        #[arg(value_name = "QST-ID")]
        id: String,
        #[arg(value_name = "TEXT", allow_hyphen_values = true)]
        text: String,
    },
    /// Run the checks of .minifactory/checks.toml, in order, in the root of this worktree,
    /// and stop at the first that does not pass: the exit code says whether all did.
    Checks,
    /// Checks a mission's branch against what a program can decide (DEC-0086).
    #[command(subcommand)]
    Check(CheckCommand),
    /// Print the method of an agent role for a project that runs on Minifactory. It reads
    /// nothing and needs no repository.
    Instructions {
        /// author, coder, reviewer, fixer or steward.
        #[arg(value_name = "ROLE")]
        role: Role,
    },
    /// Carry each mission, in the order given, from where it is to merged: make its
    /// worktree, launch the role whose turn it is from there (the coder resumes milestones
    /// under way), read the mission after each session, and merge it when it is done, with
    /// the agent from minifactory/agent.toml in the user's configuration directory
    /// ($XDG_CONFIG_HOME, else $HOME/.config; %APPDATA% on Windows). It stops, saying why and
    /// what to run next, where only a human can go on: exit 0 when every mission merged, 1
    /// for any stop, and a stop on one mission ends the run. With --step it takes only the next
    /// phase of one mission and names the one after it. A human gate.
    ///
    /// To stop a run started in the background, send it TERM: a shell starts a background
    /// command with INT ignored, and run leaves an ignored signal ignored.
    Run {
        #[arg(
            value_name = "MIS-ID",
            required_unless_present_any = ["launch", "steward"],
            num_args = 1..
        )]
        ids: Vec<String>,
        /// Launch one steward session, bound to the project and not to a mission: it
        /// reads the open notes, the initiatives, the decisions and the direction, and
        /// writes only draft initiatives and non-blocking questions (DEC-0051). Starts at
        /// the root of the main working tree. A human gate.
        #[arg(long, conflicts_with_all = ["ids", "step", "launch"])]
        steward: bool,
        /// Take only the next phase (one session of the role whose turn it is, or the
        /// merge of a done mission), then stop and print `next:` with the phase after it.
        #[arg(long)]
        step: bool,
        /// Stop a session and its children after this many seconds. The session then
        /// runs in a process group of its own, so it cannot read the terminal. On Linux a
        /// descendant that leaves the group is stopped too; on macOS and Windows such a
        /// descendant can outlive the timeout.
        #[arg(long, value_name = "SECONDS")]
        timeout: Option<NonZeroU64>,
        /// Print the next phase's command, its arguments and the environment change;
        /// launch nothing.
        #[arg(long)]
        dry_run: bool,
        /// Internal: the session of one role that `run` and `orchestrate` start from a
        /// mission's worktree. Refused by hand: only they set MINIFACTORY_LAUNCHED_BY.
        #[arg(
            long,
            hide = true,
            value_name = "ROLE",
            conflicts_with = "step",
            requires = "ids"
        )]
        launch: Option<Role>,
    },
    /// Create a mission's branch and worktree, or find them, restore the mission's drives
    /// there and print the worktree's path; with --remove, remove the worktree and keep
    /// the branch. A human gate.
    Worktree {
        #[arg(value_name = "MIS-ID")]
        id: String,
        /// Remove the worktree instead, refused while it holds unsaved work.
        #[arg(long)]
        remove: bool,
    },
    /// Merge a done mission's branch into the base in a temporary worktree, run the
    /// repository's checks there, and move the base only if both succeed. Removes the
    /// mission's worktree. A human gate.
    Merge {
        #[arg(value_name = "MIS-ID")]
        id: String,
    },
    /// Carry every validated mission in turn, oldest validation first, as `run` carries
    /// one, and look for newly validated missions after each, until none is left that it has
    /// not stopped on. A mission that waits on a question or is in problem is left as it is,
    /// any other stop holds the mission, and an interrupt ends the run. One session at a
    /// time. Exit 0 when every mission merged. A human gate.
    Orchestrate {
        /// Passed to each session: stop it and its children after this many seconds.
        #[arg(long, value_name = "SECONDS")]
        timeout: Option<NonZeroU64>,
    },
    /// Propose a decision, or pass one of its human gates.
    #[command(subcommand)]
    Decision(DecisionCommand),
    /// Create an initiative, or activate, finish or abandon one (DEC-0048).
    #[command(subcommand)]
    Initiative(InitiativeCommand),
    /// Create a mission from a plan, or pass one of its human gates.
    #[command(subcommand)]
    Mission(MissionCommand),
    /// The coder's steps on a milestone.
    #[command(subcommand)]
    Milestone(MilestoneCommand),
    /// The reviewer's verdict on a mission in review.
    #[command(subcommand)]
    Review(ReviewCommand),
    /// The fixer's steps on the items of a round.
    #[command(subcommand)]
    Fix(FixCommand),
    /// Drives: real folders under .minifactory/drives/, saved in git refs.
    #[command(subcommand)]
    Drive(DriveCommand),
    /// A question to the human, from an agent session or from the human (DEC-0017, DEC-0049); the human answers with `answer`.
    #[command(subcommand)]
    Question(QuestionCommand),
    /// Write a note, or move its status (DEC-0046).
    #[command(subcommand)]
    Note(NoteCommand),
    /// The rules of .minifactory/rules.toml (DEC-0050).
    #[command(subcommand)]
    Rules(RulesCommand),
    /// The local warehouse of events (DEC-0090), under the user's data directory.
    #[command(subcommand)]
    Events(EventsCommand),
    /// Say what slowed you down: an event of the `report` source (DEC-0091). Any role may
    /// run it at any time. It never fails the session: when the report cannot be written,
    /// it prints why and exits 0.
    Report(ReportArgs),
}

#[derive(Debug, clap::Args)]
pub struct ReportArgs {
    /// context-missing, instruction-unclear, instruction-conflict, tool-slow, tool-failed,
    /// tool-missing, search-cost, environment or other.
    #[arg(long, value_name = "KIND")]
    pub kind: minifactory_model::friction::ReportKind,
    /// What happened, in one sentence, checkable.
    #[arg(long, allow_hyphen_values = true)]
    pub observed: String,
    /// What you did instead.
    #[arg(long, allow_hyphen_values = true)]
    pub workaround: Option<String>,
    /// Files read, commands run, retries, minutes.
    #[arg(long, allow_hyphen_values = true)]
    pub cost: Option<String>,
    /// Event ids, commands, paths, decision ids.
    #[arg(long, allow_hyphen_values = true)]
    pub evidence: Option<String>,
    /// A hypothesis, apart from what you observed.
    #[arg(long = "suspected-cause", allow_hyphen_values = true)]
    pub suspected_cause: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum EventsCommand {
    /// Answer a view by name, or SQL over the view `events`.
    Query {
        #[arg(value_name = "VIEW | SQL")]
        target: String,
    },
    /// Run the sources of sources.toml, compact the closed days, drop content past 90
    /// days and evaluate the alert rules.
    Ingest,
}

#[derive(Debug, Subcommand)]
pub enum CheckCommand {
    /// Fails, one line per breach, when the branch changes a file outside the mission's
    /// touches, commits a milestone's code before its tests, removes or ignores a test, or
    /// adds a package that the report's dependencies section does not name. Reads the
    /// mission and its report.md from work/missions/<MIS-ID>-*/ at HEAD; prints nothing
    /// when all hold.
    Mission {
        #[arg(value_name = "MIS-ID")]
        id: String,
        /// The branch the mission merges into; the check starts from its common commit
        /// with HEAD.
        #[arg(long, value_name = "REV")]
        base: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum ProjectCommand {
    /// Record a project's address in this repository's git config and in projects.toml,
    /// once the server answers and speaks this CLI's protocol.
    Add {
        /// The project's address, `http(s)://host[:port]/p/<project>`.
        #[arg(value_name = "URL")]
        url: String,
    },
    /// Write every event of the project in `syncId` order as JSONL, with its snapshots,
    /// the files of its drives and its logs, as plain files that need no server to read
    /// (DEC-0109). The folder must not exist or be empty.
    Export {
        /// The folder to write.
        #[arg(value_name = "DIR")]
        dir: String,
    },
    /// Restore an export into this repository's project, which must be empty, with an
    /// owner token. The project refuses other writes until a final check finds every
    /// snapshot equal to the export's. An import that stopped starts over when run again.
    Import {
        /// The folder `project export` wrote.
        #[arg(value_name = "DIR")]
        dir: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum RulesCommand {
    /// What each rule would do now, one line for each proposal; writes nothing.
    Check,
}

impl Command {
    /// Whether this command writes (DEC-0035), so that a malformed role marker is
    /// refused before it runs. One exhaustive match: a new command must be classed here.
    /// `view` is out: it reads the marker itself, after its terminal check.
    pub fn writes(&self) -> bool {
        match self {
            Command::Init
            | Command::Project { .. }
            | Command::Login { .. }
            | Command::Checks
            | Command::Run { .. }
            | Command::Worktree { .. }
            | Command::Merge { .. }
            | Command::Orchestrate { .. }
            | Command::Answer { .. } => true,
            Command::Agents { check, words } => words.is_empty() && !check,
            Command::List { .. }
            | Command::Show { .. }
            | Command::Search { .. }
            | Command::Diff { .. }
            | Command::Notebook { .. }
            | Command::Notes(_)
            | Command::Log { .. }
            | Command::Logs { .. }
            | Command::Status
            | Command::Instructions { .. }
            | Command::View { .. } => false,
            Command::Decision(command) => match command {
                DecisionCommand::Propose { .. }
                | DecisionCommand::Redraft { .. }
                | DecisionCommand::Accept { .. }
                | DecisionCommand::Reject { .. }
                | DecisionCommand::Supersede { .. } => true,
            },
            Command::Initiative(command) => match command {
                InitiativeCommand::New { .. }
                | InitiativeCommand::Activate { .. }
                | InitiativeCommand::Done { .. }
                | InitiativeCommand::Abandon { .. } => true,
                InitiativeCommand::Show { .. } | InitiativeCommand::List => false,
            },
            Command::Mission(command) => match command {
                MissionCommand::New { .. }
                | MissionCommand::Ready { .. }
                | MissionCommand::Resolve { .. }
                | MissionCommand::Hold { .. }
                | MissionCommand::Release { .. }
                | MissionCommand::Abandon { .. } => true,
            },
            Command::Milestone(command) => match command {
                MilestoneCommand::Start { .. }
                | MilestoneCommand::TestsWritten { .. }
                | MilestoneCommand::ImplementationDone { .. }
                | MilestoneCommand::Done { .. } => true,
            },
            Command::Review(command) => match command {
                ReviewCommand::Valid { .. } | ReviewCommand::NotValid { .. } => true,
            },
            Command::Fix(command) => match command {
                FixCommand::Start { .. } | FixCommand::Done { .. } => true,
            },
            Command::Drive(command) => match command {
                DriveCommand::Create { .. }
                | DriveCommand::Save { .. }
                | DriveCommand::Restore { .. }
                | DriveCommand::Clean { .. }
                | DriveCommand::Caps { .. } => true,
                DriveCommand::Status { .. } => false,
            },
            Command::Question(command) => match command {
                QuestionCommand::Ask { .. }
                | QuestionCommand::Answer { .. }
                | QuestionCommand::Decline { .. } => true,
            },
            Command::Rules(command) => match command {
                RulesCommand::Check => false,
            },
            // The warehouse is outside the store and the repository.
            Command::Events(command) => match command {
                EventsCommand::Query { .. } | EventsCommand::Ingest => false,
            },
            Command::Report(_) => false,
            Command::Check(command) => match command {
                CheckCommand::Mission { .. } => false,
            },
            Command::Note(command) => match command {
                NoteCommand::Write(_)
                | NoteCommand::Claim { .. }
                | NoteCommand::Fix { .. }
                | NoteCommand::Mitigate { .. }
                | NoteCommand::Obsolete { .. }
                | NoteCommand::Archive { .. }
                | NoteCommand::MoveToProject { .. }
                | NoteCommand::Accept { .. }
                | NoteCommand::Acknowledge { .. }
                | NoteCommand::Close { .. }
                | NoteCommand::Import { .. } => true,
            },
        }
    }
}

impl Command {
    /// Whether the steward may run this command (DEC-0051): every command that does not
    /// write, `initiative new` and `question ask`. One exhaustive match beside
    /// [`Command::writes`]: a new writing command is refused to the steward until it is
    /// classed here.
    pub fn steward_may(&self) -> bool {
        match self {
            Command::Init
            | Command::Project { .. }
            | Command::Login { .. }
            | Command::Checks
            | Command::Run { .. }
            | Command::Worktree { .. }
            | Command::Merge { .. }
            | Command::Orchestrate { .. }
            | Command::Answer { .. } => false,
            Command::Agents { check, words } => *check || !words.is_empty(),
            Command::List { .. }
            | Command::Show { .. }
            | Command::Search { .. }
            | Command::Diff { .. }
            | Command::Notebook { .. }
            | Command::Notes(_)
            | Command::Log { .. }
            | Command::Logs { .. }
            | Command::Status
            | Command::Instructions { .. }
            | Command::View { .. } => true,
            Command::Decision(command) => match command {
                DecisionCommand::Propose { .. }
                | DecisionCommand::Redraft { .. }
                | DecisionCommand::Accept { .. }
                | DecisionCommand::Reject { .. }
                | DecisionCommand::Supersede { .. } => false,
            },
            Command::Initiative(command) => match command {
                InitiativeCommand::New { .. }
                | InitiativeCommand::Show { .. }
                | InitiativeCommand::List => true,
                InitiativeCommand::Activate { .. }
                | InitiativeCommand::Done { .. }
                | InitiativeCommand::Abandon { .. } => false,
            },
            Command::Mission(command) => match command {
                MissionCommand::New { .. }
                | MissionCommand::Ready { .. }
                | MissionCommand::Resolve { .. }
                | MissionCommand::Hold { .. }
                | MissionCommand::Release { .. }
                | MissionCommand::Abandon { .. } => false,
            },
            Command::Milestone(command) => match command {
                MilestoneCommand::Start { .. }
                | MilestoneCommand::TestsWritten { .. }
                | MilestoneCommand::ImplementationDone { .. }
                | MilestoneCommand::Done { .. } => false,
            },
            Command::Review(command) => match command {
                ReviewCommand::Valid { .. } | ReviewCommand::NotValid { .. } => false,
            },
            Command::Fix(command) => match command {
                FixCommand::Start { .. } | FixCommand::Done { .. } => false,
            },
            Command::Drive(command) => match command {
                DriveCommand::Create { .. }
                | DriveCommand::Save { .. }
                | DriveCommand::Restore { .. }
                | DriveCommand::Clean { .. }
                | DriveCommand::Caps { .. } => false,
                DriveCommand::Status { .. } => true,
            },
            Command::Question(command) => match command {
                QuestionCommand::Ask { .. } => true,
                QuestionCommand::Answer { .. } | QuestionCommand::Decline { .. } => false,
            },
            Command::Rules(command) => match command {
                RulesCommand::Check => true,
            },
            Command::Events(command) => match command {
                EventsCommand::Query { .. } | EventsCommand::Ingest => true,
            },
            // Friction is the steward's to report too.
            Command::Report(_) => true,
            Command::Check(command) => match command {
                CheckCommand::Mission { .. } => true,
            },
            Command::Note(command) => match command {
                NoteCommand::Write(_)
                | NoteCommand::Claim { .. }
                | NoteCommand::Fix { .. }
                | NoteCommand::Mitigate { .. }
                | NoteCommand::Obsolete { .. }
                | NoteCommand::Archive { .. }
                | NoteCommand::MoveToProject { .. }
                | NoteCommand::Accept { .. }
                | NoteCommand::Acknowledge { .. }
                | NoteCommand::Close { .. }
                | NoteCommand::Import { .. } => false,
            },
        }
    }
}

/// The six note types of DEC-0046 that `note write` takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum NoteType {
    Debt,
    Defect,
    Risk,
    Note,
    Trap,
    Alert,
}

/// The seven types `notes` reads: the six of `note write`, and the question (DEC-0049),
/// which is asked with `question ask`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ListedType {
    Debt,
    Defect,
    Risk,
    Note,
    Trap,
    Alert,
    Question,
}

impl ListedType {
    /// The type of `note write` it is, none for the question.
    pub const fn note(self) -> Option<NoteType> {
        match self {
            ListedType::Debt => Some(NoteType::Debt),
            ListedType::Defect => Some(NoteType::Defect),
            ListedType::Risk => Some(NoteType::Risk),
            ListedType::Note => Some(NoteType::Note),
            ListedType::Trap => Some(NoteType::Trap),
            ListedType::Alert => Some(NoteType::Alert),
            ListedType::Question => None,
        }
    }
}

/// What `notes` takes. The filters combine: a note is listed when it passes each.
#[derive(Debug, Args)]
pub struct NotesArgs {
    /// Every status, not only the live ones.
    #[arg(long, conflicts_with = "status")]
    pub all: bool,
    /// Only the notes in this status.
    #[arg(long, value_name = "STATUS", allow_hyphen_values = true)]
    pub status: Option<String>,
    /// Only the notes of this type.
    #[arg(long = "type", value_name = "TYPE")]
    pub kind: Option<ListedType>,
    /// Only the notes at this scope: project, or the identifier of a mission or of an
    /// initiative.
    #[arg(long, value_name = "SCOPE", allow_hyphen_values = true)]
    pub scope: Option<String>,
    /// Only the notes with a code link that one of this mission's touches matches.
    #[arg(long = "for", value_name = "MIS-ID", allow_hyphen_values = true)]
    pub mission: Option<String>,
    /// Debt: urgent, high, medium or low.
    #[arg(long, value_name = "PRIORITY", allow_hyphen_values = true)]
    pub priority: Option<String>,
    /// Debt and defect: XS, S, M, L or XL.
    #[arg(long, value_name = "EFFORT", allow_hyphen_values = true)]
    pub effort: Option<String>,
    /// Defect and risk: critical, high, medium or low.
    #[arg(long, value_name = "SEVERITY", allow_hyphen_values = true)]
    pub severity: Option<String>,
    /// Defect: reproduced or read only.
    #[arg(long, value_name = "EVIDENCE", allow_hyphen_values = true)]
    pub evidence: Option<String>,
    /// Defect and risk: normal use, plausible misuse or crafted.
    #[arg(long, value_name = "ACTOR", allow_hyphen_values = true)]
    pub actor: Option<String>,
    /// Alert: warning or critical.
    #[arg(long, value_name = "LEVEL", allow_hyphen_values = true)]
    pub level: Option<String>,
    /// Question: true or false.
    #[arg(long, value_name = "BOOL", allow_hyphen_values = true)]
    pub blocking: Option<String>,
}

/// What `note write` takes. Each type requires exactly its own property options.
#[derive(Debug, Args)]
pub struct NoteWrite {
    /// debt, defect, risk, note, trap or alert.
    #[arg(value_name = "TYPE")]
    pub kind: NoteType,
    /// One line, at most 120 characters.
    #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
    pub title: String,
    /// Several lines, at most 2048 bytes.
    #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
    pub body: Option<String>,
    /// project, or the identifier of a mission or of an active initiative.
    #[arg(long, value_name = "SCOPE", allow_hyphen_values = true)]
    pub scope: String,
    /// An identifier, `<DRV-ID>:<PATH>` or `<PATH>@<COMMIT>`; repeat it for more.
    #[arg(long = "link", value_name = "LINK", allow_hyphen_values = true)]
    pub links: Vec<String>,
    /// Debt: urgent, high, medium or low.
    #[arg(long, value_name = "PRIORITY", allow_hyphen_values = true)]
    pub priority: Option<String>,
    /// Debt and defect: XS, S, M, L or XL.
    #[arg(long, value_name = "EFFORT", allow_hyphen_values = true)]
    pub effort: Option<String>,
    /// Defect and risk: critical, high, medium or low.
    #[arg(long, value_name = "SEVERITY", allow_hyphen_values = true)]
    pub severity: Option<String>,
    /// Defect: reproduced or read only.
    #[arg(long, value_name = "EVIDENCE", allow_hyphen_values = true)]
    pub evidence: Option<String>,
    /// Defect and risk: normal use, plausible misuse or crafted.
    #[arg(long, value_name = "ACTOR", allow_hyphen_values = true)]
    pub actor: Option<String>,
    /// Alert: warning or critical.
    #[arg(long, value_name = "LEVEL", allow_hyphen_values = true)]
    pub level: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum NoteCommand {
    /// Write a note of one of the six types, at a scope, from an agent session or as the human.
    Write(NoteWrite),
    /// Claim that a debt or a defect is fixed, with a link to the fix. The reviewer sets it fixed.
    Claim {
        #[arg(value_name = "ID")]
        id: String,
        /// A code link, or the identifier of the fix item or milestone that fixed it.
        #[arg(long, value_name = "LINK", allow_hyphen_values = true)]
        link: String,
    },
    /// Set a debt or a defect fixed.
    Fix {
        #[arg(value_name = "ID")]
        id: String,
    },
    /// Set a risk mitigated.
    Mitigate {
        #[arg(value_name = "ID")]
        id: String,
    },
    /// Set a debt, a defect, a risk or a trap obsolete, with the reason.
    Obsolete {
        #[arg(value_name = "ID")]
        id: String,
        #[arg(value_name = "REASON", allow_hyphen_values = true)]
        reason: String,
    },
    /// Archive a note.
    Archive {
        #[arg(value_name = "ID")]
        id: String,
    },
    /// Move any note to the project scope.
    MoveToProject {
        #[arg(value_name = "ID")]
        id: String,
    },
    /// Accept a risk. A human gate.
    Accept {
        #[arg(value_name = "ID")]
        id: String,
    },
    /// Acknowledge a raised alert. A human gate.
    Acknowledge {
        #[arg(value_name = "ID")]
        id: String,
    },
    /// Close an acknowledged alert. A human gate.
    Close {
        #[arg(value_name = "ID")]
        id: String,
    },
    /// Import the notes of the archive drive named notebook, once (DEC-0046). A human gate.
    Import {
        /// Print what each file would become and write nothing.
        #[arg(long)]
        dry_run: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum QuestionCommand {
    /// Ask the human from an agent session, or ask as the human: the question waits for an answer,
    /// listed by `status`. An agent's mission and session come from MINIFACTORY_SESSION.
    Ask {
        /// One or more lines.
        #[arg(value_name = "TEXT", allow_hyphen_values = true)]
        text: String,
        /// An answer the agent proposes: one line each, at most nine.
        #[arg(long = "option", value_name = "TEXT", allow_hyphen_values = true)]
        options: Vec<String>,
        /// project, or the identifier of a mission or of an active initiative; an agent's own
        /// mission by default, required for the human.
        #[arg(long, value_name = "SCOPE", allow_hyphen_values = true)]
        scope: Option<String>,
        /// An identifier, `<DRV-ID>:<PATH>` or `<PATH>@<COMMIT>`; repeat it for more.
        #[arg(long = "link", value_name = "LINK", allow_hyphen_values = true)]
        links: Vec<String>,
        /// true or false: whether the role that asks waits for the answer. True by default for an
        /// agent at its own mission, false everywhere else.
        #[arg(long, value_name = "BOOL", allow_hyphen_values = true)]
        blocking: Option<String>,
        /// What the agent assumes if nobody answers; only a question that does not block states one.
        #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
        assumption: Option<String>,
    },
    /// Answer a question routed to the author from what the record says, naming what was read
    /// (DEC-0066). The author's step: the human answers with `answer`.
    Answer {
        /// The question, QST-NNNN.
        id: String,
        #[arg(value_name = "TEXT", allow_hyphen_values = true)]
        text: String,
        /// A decision, a file or any record the answer comes from.
        #[arg(long = "from-record", value_name = "REF", allow_hyphen_values = true)]
        from_record: String,
    },
    /// Pass a routed question to the human, saying why the record cannot answer it (DEC-0066).
    /// The author's step.
    Decline {
        /// The question, QST-NNNN.
        id: String,
        #[arg(value_name = "REASON", allow_hyphen_values = true)]
        reason: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum DriveCommand {
    /// Create a drive. A human gate.
    #[command(hide = true)]
    Create {
        #[arg(long, allow_hyphen_values = true)]
        name: String,
        /// project, initiative, mission or session (shared reads as project).
        #[arg(long)]
        scope: Scope,
        /// imposed or free.
        #[arg(long)]
        layout: Layout,
        /// A role that may save the drive; the scope's default writers when none is
        /// given (reviewer for project, author and reviewer for initiative).
        #[arg(long = "writer", value_name = "ROLE")]
        writers: Vec<Role>,
        /// A role that may restore the drive; everyone when none is given.
        #[arg(long = "reader", value_name = "ROLE")]
        readers: Vec<Role>,
        /// The active initiative a drive of scope initiative belongs to.
        #[arg(long, value_name = "INI-ID")]
        initiative: Option<String>,
        /// The running session a drive of scope session belongs to.
        #[arg(long, value_name = "SES-ID")]
        session: Option<String>,
    },
    /// Save the drive's folder as a new commit of its content ref.
    Save {
        #[arg(value_name = "DRV-ID")]
        id: String,
        #[arg(long, allow_hyphen_values = true)]
        message: Option<String>,
    },
    /// Write the drive's latest save into its folder.
    Restore {
        #[arg(value_name = "DRV-ID")]
        id: String,
    },
    /// What changed in the folder since it was restored, and whether the ref moved.
    Status {
        #[arg(value_name = "DRV-ID")]
        id: String,
    },
    /// Set the drive's size caps, in bytes and in files; either or both. A human gate
    /// (DEC-0018).
    #[command(hide = true)]
    Caps {
        #[arg(value_name = "DRV-ID")]
        id: String,
        #[arg(long, value_name = "N")]
        bytes: Option<u64>,
        #[arg(long, value_name = "N")]
        files: Option<u64>,
    },
    /// Delete the content of a drive whose mission is done or abandoned, or of every
    /// such drive when no identifier is given. A human gate (DEC-0014).
    #[command(hide = true)]
    Clean {
        #[arg(value_name = "DRV-ID")]
        id: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum ReviewCommand {
    /// The mission is valid: it is done.
    Valid {
        #[arg(value_name = "MIS-ID")]
        id: String,
    },
    /// The mission is not valid: each finding becomes a fix item of the next round.
    /// After the last round, the mission goes to problem and a human decides.
    NotValid {
        #[arg(value_name = "MIS-ID")]
        id: String,
        /// One finding: its first line is the item's title, the whole text its body.
        #[arg(long = "finding", value_name = "TEXT", allow_hyphen_values = true)]
        findings: Vec<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum FixCommand {
    /// Start an item of the open round.
    Start {
        #[arg(value_name = "FIX-ID")]
        id: String,
    },
    /// Close an item; the last one of the round also requests the review.
    Done {
        #[arg(value_name = "FIX-ID")]
        id: String,
    },
}

/// What a human decides for a mission in problem.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ResolutionArg {
    /// The work stands as it is.
    Done,
    /// The work is given up.
    Abandoned,
}

impl ResolutionArg {
    pub const fn resolution(self) -> Resolution {
        match self {
            ResolutionArg::Done => Resolution::Done,
            ResolutionArg::Abandoned => Resolution::Abandoned,
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum MilestoneCommand {
    /// Start the next milestone of the plan; the first also starts the mission.
    Start {
        #[arg(value_name = "MIL-ID")]
        id: String,
    },
    /// Record that the tests are written, with the hash of the test files.
    TestsWritten {
        #[arg(value_name = "MIL-ID")]
        id: String,
        /// The test files, or directories of them, whose content is hashed.
        #[arg(long, required = true, num_args = 1.., value_name = "PATH")]
        files: Vec<PathBuf>,
    },
    /// Record that the implementation is done, with the hash of the files.
    ImplementationDone {
        #[arg(value_name = "MIL-ID")]
        id: String,
        /// The files, or directories of them, whose content is hashed.
        #[arg(long, required = true, num_args = 1.., value_name = "PATH")]
        files: Vec<PathBuf>,
    },
    /// Close the milestone; the last one also requests the review.
    Done {
        #[arg(value_name = "MIL-ID")]
        id: String,
    },
}

/// The template of a decision (DEC-0068). Given whole or not at all.
#[derive(Debug, Args)]
pub struct TemplateArgs {
    /// product, architecture or process.
    #[arg(long, value_name = "KIND")]
    pub kind: Option<String>,
    /// What is decided, in one or two sentences.
    #[arg(long, allow_hyphen_values = true)]
    pub decided: Option<String>,
    /// What we gain.
    #[arg(long, allow_hyphen_values = true)]
    pub gain: Option<String>,
    /// What we risk.
    #[arg(long, allow_hyphen_values = true)]
    pub risk: Option<String>,
    /// XS, S, M, L or XL.
    #[arg(long, value_name = "SIZE")]
    pub size: Option<String>,
    /// What the size means here, such as "1 mission".
    #[arg(long, allow_hyphen_values = true)]
    pub size_means: Option<String>,
    /// The condition that would make the decision wrong.
    #[arg(long, allow_hyphen_values = true)]
    pub review_if: Option<String>,
    /// What it came from: a pitch, a bench, a question, a ticket or the human.
    #[arg(long = "from", allow_hyphen_values = true)]
    pub origin: Option<String>,
}

/// The drafts of a delta on the Product (DEC-0068), applied in this order: adds, changes,
/// ends.
#[derive(Debug, Args)]
pub struct DeltaArgs {
    /// Add an entry: its content as JSON, such as
    /// `{"entry":"term","id":"TRM-0001","name":"Word","meaning":"..."}`.
    #[arg(long, value_name = "JSON", allow_hyphen_values = true)]
    pub add: Vec<String>,
    /// Change an entry: the entry, the version it was written on and its new content as JSON.
    #[arg(
        long,
        num_args = 3,
        value_names = ["ENTRY", "VERSION", "JSON"],
        allow_hyphen_values = true
    )]
    pub change: Vec<String>,
    /// End an entry: the entry and the version it was written on.
    #[arg(long, num_args = 2, value_names = ["ENTRY", "VERSION"])]
    pub end: Vec<String>,
}

#[expect(
    clippy::large_enum_variant,
    reason = "a command is parsed once and moved once"
)]
#[derive(Debug, Subcommand)]
pub enum DecisionCommand {
    /// Allocate a decision identifier and create the decision, proposed.
    ///
    /// With a template (`--kind` and the options after it, all required together) it says
    /// what it gains, what it risks and how big it is (DEC-0068); `--add`, `--change` and
    /// `--end` draft the delta it applies to the Product when accepted.
    Propose {
        #[arg(long, allow_hyphen_values = true)]
        title: String,
        /// The reasoning, in markdown.
        #[arg(long, allow_hyphen_values = true)]
        body: String,
        #[command(flatten)]
        template: TemplateArgs,
        #[command(flatten)]
        delta: DeltaArgs,
    },
    /// Rewrite the delta of a decision that went back to draft, and propose it again.
    Redraft {
        #[arg(value_name = "DEC-ID")]
        id: String,
        #[command(flatten)]
        delta: DeltaArgs,
    },
    /// Accept a proposed decision. A human gate.
    Accept {
        #[arg(value_name = "DEC-ID")]
        id: String,
    },
    /// Reject a proposed decision. A human gate.
    Reject {
        #[arg(value_name = "DEC-ID")]
        id: String,
    },
    /// Supersede an accepted decision by another accepted one. A human gate.
    Supersede {
        #[arg(value_name = "DEC-ID")]
        id: String,
        /// The accepted decision that replaces it.
        #[arg(long, value_name = "DEC-ID")]
        by: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum InitiativeCommand {
    /// Create an initiative, as a draft that waits for the human to activate it.
    New {
        #[arg(long, allow_hyphen_values = true)]
        title: String,
        /// What the initiative is for, in a few lines.
        #[arg(long, allow_hyphen_values = true)]
        goal: String,
        /// A live note, debt, defect, risk, trap, question or alert it gathers, given
        /// once for each; none is gathered by another draft or active initiative. The
        /// steward gives at least one (DEC-0051).
        #[arg(long = "link", value_name = "ID", allow_hyphen_values = true)]
        links: Vec<String>,
    },
    /// Activate a draft initiative. A human gate.
    Activate {
        #[arg(value_name = "INI-ID")]
        id: String,
    },
    /// Finish an active initiative, once none of its missions is under way. A human gate.
    Done {
        #[arg(value_name = "INI-ID")]
        id: String,
    },
    /// Give up a draft or an active initiative; its missions stay as they are. A human
    /// gate.
    Abandon {
        #[arg(value_name = "INI-ID")]
        id: String,
    },
    /// One initiative, as `show` prints it, with its missions.
    Show {
        #[arg(value_name = "INI-ID")]
        id: String,
    },
    /// The initiatives, as `list initiatives` prints them.
    List,
}

#[derive(Debug, Subcommand)]
pub enum MissionCommand {
    /// Create a mission and its milestones from a plan file, as a draft. The plan is
    /// fixed once created: changing it is a new mission.
    New {
        /// A TOML file: title, body, decided, difficulty, model, and [[milestones]] with
        /// position, title, body.
        #[arg(long, value_name = "PLAN")]
        from: PathBuf,
    },
    /// Validate a draft mission so the coder may start. A human gate.
    Ready {
        #[arg(value_name = "MIS-ID")]
        id: String,
    },
    /// Decide what becomes of a mission in problem. A human gate.
    Resolve {
        #[arg(value_name = "MIS-ID")]
        id: String,
        #[arg(value_name = "RESOLUTION")]
        resolution: ResolutionArg,
    },
    /// Stop a mission for a reason only a human can clear. A human gate.
    Hold {
        #[arg(value_name = "MIS-ID")]
        id: String,
        /// Why it is stopped, in one line.
        #[arg(value_name = "REASON", allow_hyphen_values = true)]
        reason: String,
        /// The command the human runs next, in one line.
        #[arg(long, value_name = "COMMAND", allow_hyphen_values = true)]
        next: String,
    },
    /// Return a held mission to the state it was held in. A human gate.
    Release {
        #[arg(value_name = "MIS-ID")]
        id: String,
    },
    /// Give up a mission that is open (draft, ready, running, review, held or in problem)
    /// while no session of it is live. A human gate.
    Abandon {
        #[arg(value_name = "MIS-ID")]
        id: String,
    },
}

/// The types `list` takes, by the plural of their folder.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Kind {
    Missions,
    Milestones,
    Fixes,
    Decisions,
    Drives,
    Sessions,
    Questions,
    Initiatives,
}

impl Kind {
    pub const fn entity(self) -> EntityKind {
        match self {
            Kind::Missions => EntityKind::Mission,
            Kind::Milestones => EntityKind::Milestone,
            Kind::Fixes => EntityKind::Fix,
            Kind::Decisions => EntityKind::Decision,
            Kind::Drives => EntityKind::Drive,
            Kind::Sessions => EntityKind::Session,
            Kind::Questions => EntityKind::Question,
            Kind::Initiatives => EntityKind::Initiative,
        }
    }
}
