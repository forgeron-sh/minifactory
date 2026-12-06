//! The commands and their options.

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
    /// This machine's file, `machine.toml`: the projects it serves with a priority each and
    /// its pools of runners (DEC-0103).
    Machine {
        #[command(subcommand)]
        command: MachineCommand,
    },
    /// Check that this machine can run the factory and say what is missing, with the fix.
    /// Changes nothing; exits 1 when a check fails.
    Doctor,
    /// The runner of this machine: it claims the jobs of its projects and runs them.
    Runner {
        #[command(subcommand)]
        command: RunnerCommand,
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
    /// Retired (DEC-0067): fails naming `ticket`, `architecture pitfalls` and `research`.
    #[command(hide = true, disable_help_flag = true)]
    Notes {
        /// Whatever the retired command took, ignored.
        #[arg(num_args = 0.., allow_hyphen_values = true, trailing_var_arg = true)]
        words: Vec<String>,
    },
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
    /// Every agent and what each one does. `agents list` prints each agent with its kind,
    /// trigger, model and last run; `agents <name> --help` says what one is for, and `run`,
    /// `instructions`, `status` and `history` work the same for each. `agents file` writes
    /// AGENTS.md at the root of the working tree from the accepted decisions.
    Agents {
        /// With `file`: write nothing; exit 1 when AGENTS.md is missing or differs from what
        /// would be written.
        #[arg(long)]
        check: bool,
        /// `file`, `list`, or the name of an agent and what to ask of it.
        #[arg(
            value_name = "WORDS",
            trailing_var_arg = true,
            allow_hyphen_values = true
        )]
        words: Vec<String>,
    },
    /// Ask for a frozen case of the replay set to run under an instructions version and a
    /// model, in a worktree of a runner and without touching the store (DEC-0088). The case
    /// is checked here; nothing runs on this machine.
    Replay {
        /// The case file: its base commit, mission and reference outcome.
        #[arg(value_name = "CASE")]
        case: std::path::PathBuf,
        /// The version of the instructions set to run under.
        #[arg(long, value_name = "VERSION")]
        instructions: String,
        /// The model to run under, as agent.toml names it.
        #[arg(long, value_name = "NAME")]
        model: String,
    },
    /// Answer an open question, blocking or not. A human gate.
    Answer {
        #[arg(value_name = "QST-ID")]
        id: String,
        #[arg(value_name = "TEXT", allow_hyphen_values = true)]
        text: String,
        /// Where the answer goes: `local` (this mission only), `decision` (a proposed decision
        /// holding the answer) or a ticket identifier such as TSK-0001. Required.
        #[arg(long, value_name = "DESTINATION", allow_hyphen_values = true)]
        to: Option<String>,
    },
    /// Run the checks of .minifactory/checks.toml, in order, in the root of this worktree,
    /// and stop at the first that does not pass: the exit code says whether all did.
    Checks,
    /// Checks a mission's branch against what a program can decide (DEC-0086).
    #[command(subcommand)]
    Check(CheckCommand),
    /// Write the workspace of a mission under .minifactory/ of this worktree: the files a
    /// session reads, read-only and never committed (DEC-0115). It prints the path of the
    /// README.
    Start {
        /// The mission, or the session whose mission and role it takes.
        #[arg(value_name = "MIS-ID|SES-ID")]
        id: String,
        /// Rewrite only the files that changed since, and remove the ones that went away.
        #[arg(long)]
        refresh: bool,
        /// The role the workspace is made for. A session's own, else the role marker's,
        /// else coder.
        #[arg(long, value_name = "ROLE")]
        role: Option<Role>,
    },
    /// End the session: send what the drives still hold, then refuse, one reason a line,
    /// while a drive file is unsynced or in conflict, a milestone is left open, the
    /// branch is not pushed or the report is missing (DEC-0117). With nothing left it
    /// removes the loaded skill and ends the session.
    Finish {
        /// The session to end; the runner's `MINIFACTORY_SESSION` when not given.
        #[arg(long, value_name = "SES-ID")]
        session: Option<String>,
    },
    /// Print the method of an agent role for a project that runs on Minifactory. It reads
    /// nothing and needs no repository.
    Instructions {
        /// author, coder, reviewer, fixer or triage.
        #[arg(value_name = "ROLE")]
        role: Role,
    },
    /// Ask the server to run missions, or one triage session, on a runner. Nothing runs on
    /// this machine: the server releases the job it holds and says where it waits; the
    /// next runner that is free takes it. A human gate.
    Run {
        #[arg(
            value_name = "MIS-ID",
            required_unless_present = "triage",
            num_args = 1..
        )]
        ids: Vec<String>,
        /// Ask for one triage session, bound to the project and not to a mission
        /// (DEC-0114).
        #[arg(long, conflicts_with = "ids")]
        triage: bool,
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
    /// Propose a decision, or pass one of its human gates.
    #[command(subcommand)]
    Decision(DecisionCommand),
    /// Write research, or list and show it with how stale it is (DEC-0071).
    #[command(subcommand)]
    Research(ResearchCommand),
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
    /// Pose a problem for a rational decision, read a bench or drop it (DEC-0075).
    #[command(subcommand)]
    Bench(BenchCommand),
    /// Write a trap or a ticket, or move a trap's status (DEC-0046, DEC-0067).
    #[command(subcommand)]
    Note(NoteCommand),
    /// List, show, write and triage tickets (DEC-0065).
    #[command(subcommand)]
    Ticket(TicketCommand),
    /// The rules of .minifactory/rules.toml (DEC-0050).
    #[command(subcommand)]
    Rules(RulesCommand),
    /// The project's events (DEC-0090, DEC-0106), answered by its server.
    #[command(subcommand)]
    Events(EventsCommand),
    /// Show the factory's Settings, or set one key of it. Setting is a human gate.
    #[command(subcommand)]
    Settings(SettingsCommand),
    /// The deliveries (DLV): the result a group of missions aims at. A new one is a draft;
    /// every move after it is a human gate, judged by the server.
    #[command(subcommand)]
    Delivery(DeliveryCommand),
    /// The initiatives (INI): the result aimed at over a period, with a measure and a
    /// target. A new one is a draft; every move after it is a human gate, judged by the
    /// server, and a reading of the measure is open to every role.
    #[command(subcommand)]
    Initiative(InitiativeCommand),
    /// The pitches (PIT): a problem and a solution tried on paper before any mission. Open
    /// to every role; `bet` proposes the decision whose acceptance is the bet.
    #[command(subcommand)]
    Pitch(PitchCommand),
    /// Say what slowed you down: an event of the `report` source (DEC-0091). Any role may
    /// run it at any time. It never fails the session: when the report cannot be written,
    /// it prints why and exits 0.
    Report(ReportArgs),
}

#[derive(Debug, Subcommand)]
pub enum DeliveryCommand {
    /// List the deliveries.
    List {
        /// Keep only the deliveries in this state.
        #[arg(long, value_name = "STATE")]
        state: Option<String>,
    },
    /// Show one delivery.
    Show {
        #[arg(value_name = "DLV-ID")]
        id: String,
    },
    /// Create a draft delivery. A triage's is marked as its proposal.
    New {
        #[arg(long, allow_hyphen_values = true)]
        title: String,
        /// The result aimed at, in a few lines.
        #[arg(long, allow_hyphen_values = true)]
        goal: String,
        /// The initiative it serves.
        #[arg(long, value_name = "INI-ID")]
        initiative: Option<String>,
    },
    /// Propose the decision whose acceptance plans a draft delivery.
    Plan {
        #[arg(value_name = "DLV-ID")]
        id: String,
    },
    /// Start a planned delivery. A human gate.
    Start {
        #[arg(value_name = "DLV-ID")]
        id: String,
    },
    /// Put an active delivery in review. A human gate.
    Review {
        #[arg(value_name = "DLV-ID")]
        id: String,
    },
    /// Finish a delivery in review. A human gate.
    Done {
        #[arg(value_name = "DLV-ID")]
        id: String,
    },
    /// Give up a delivery that is not finished. A human gate.
    Abandon {
        #[arg(value_name = "DLV-ID")]
        id: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum PitchCommand {
    /// List the pitches.
    List {
        /// Keep only the pitches in this state.
        #[arg(long, value_name = "STATE")]
        state: Option<String>,
    },
    /// Show one pitch.
    Show {
        #[arg(value_name = "PIT-ID")]
        id: String,
    },
    /// Write a pitch, an idea to explore.
    New {
        #[arg(long, allow_hyphen_values = true)]
        title: String,
        /// The problem, in a few lines.
        #[arg(long, allow_hyphen_values = true)]
        problem: String,
        /// A request in the backlog the pitch answers; it moves to shaping. Repeatable.
        #[arg(long, value_name = "TICKET-ID")]
        ticket: Vec<String>,
        /// Research the pitch rests on. Repeatable.
        #[arg(long, value_name = "RES-ID")]
        research: Vec<String>,
        /// The initiative it serves.
        #[arg(long, value_name = "INI-ID")]
        initiative: Option<String>,
    },
    /// Start exploring an idea.
    Explore {
        #[arg(value_name = "PIT-ID")]
        id: String,
    },
    /// Settle an exploring pitch: its appetite and its solution, then it is shaped.
    Shape {
        #[arg(value_name = "PIT-ID")]
        id: String,
        /// What the problem is worth, such as "two weeks".
        #[arg(long, allow_hyphen_values = true)]
        appetite: String,
        #[arg(long, allow_hyphen_values = true)]
        solution: String,
        #[arg(long, allow_hyphen_values = true)]
        rabbit_holes: Option<String>,
        #[arg(long = "no-go", allow_hyphen_values = true)]
        no_gos: Option<String>,
        /// The change to the Product the pitch proposes.
        #[arg(long, allow_hyphen_values = true)]
        delta: Option<String>,
    },
    /// Give up a pitch that is not bet on.
    Drop {
        #[arg(value_name = "PIT-ID")]
        id: String,
        #[arg(long, allow_hyphen_values = true)]
        reason: String,
    },
    /// Propose the decision whose acceptance bets on a shaped pitch: it creates a delivery,
    /// or adds the pitch to an active one.
    Bet {
        #[arg(value_name = "PIT-ID")]
        id: String,
        /// Add the pitch to this active delivery instead of creating one.
        #[arg(long, value_name = "DLV-ID")]
        into: Option<String>,
        #[arg(long, value_name = "XS|S|M|L|XL", default_value = "M")]
        size: minifactory_model::decision::Size,
    },
}

#[derive(Debug, Subcommand)]
pub enum InitiativeCommand {
    /// List the initiatives.
    List {
        /// Keep only the initiatives in this state.
        #[arg(long, value_name = "STATE")]
        state: Option<String>,
    },
    /// Show one initiative.
    Show {
        #[arg(value_name = "INI-ID")]
        id: String,
    },
    /// Create a draft initiative.
    New {
        #[arg(long, allow_hyphen_values = true)]
        title: String,
        /// Why it matters, in a few lines.
        #[arg(long, allow_hyphen_values = true)]
        why: String,
        /// What is measured and in which unit, in one line.
        #[arg(long, allow_hyphen_values = true)]
        measure: String,
        /// The value the measure should reach.
        #[arg(long, allow_negative_numbers = true)]
        target: i64,
        /// Start of the period, a date such as 2026-01-31 or seconds since the epoch. Now
        /// by default.
        #[arg(long, value_name = "DATE")]
        from: Option<String>,
        /// End of the period, in the same forms.
        #[arg(long, value_name = "DATE")]
        to: String,
    },
    /// Propose the decision whose acceptance plans a draft initiative.
    Plan {
        #[arg(value_name = "INI-ID")]
        id: String,
    },
    /// Start a planned initiative. A human gate.
    Start {
        #[arg(value_name = "INI-ID")]
        id: String,
    },
    /// Put an active initiative in review. A human gate.
    Review {
        #[arg(value_name = "INI-ID")]
        id: String,
    },
    /// Record that an initiative in review reached its target. A human gate.
    Achieve {
        #[arg(value_name = "INI-ID")]
        id: String,
    },
    /// Give up an initiative that is not finished. A human gate.
    Drop {
        #[arg(value_name = "INI-ID")]
        id: String,
    },
    /// Record a reading of the measure of an active initiative. Open to every role.
    Measure {
        #[arg(value_name = "INI-ID")]
        id: String,
        #[arg(value_name = "VALUE", allow_negative_numbers = true)]
        value: i64,
    },
    /// Change the target. A human gate: an agent never moves the goal it reads against.
    Retarget {
        #[arg(value_name = "INI-ID")]
        id: String,
        #[arg(value_name = "TARGET", allow_negative_numbers = true)]
        target: i64,
    },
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
pub enum SettingsCommand {
    /// Every key of the Settings with its value, one per line.
    Show,
    /// Change one key. The server refuses a fixed gate that is not `human`, and a value out
    /// of range. A human gate.
    Set {
        /// model.<role>, effort.<role>, fix-rounds, merge-method, gating-workflow,
        /// pull-request-label, sessions-at-once, inspection-every,
        /// monthly-budget, budget-warning, transcript-days or gate.<gate>.
        #[arg(value_name = "KEY")]
        key: String,
        /// The value; `none` clears gating-workflow and monthly-budget, and a gate takes
        /// `human`, `auto` or `veto 1d`.
        #[arg(value_name = "VALUE", num_args = 1.., required = true, allow_hyphen_values = true)]
        value: Vec<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum EventsCommand {
    /// Answer a view by name, or SQL over the view `events`, on the project's server.
    Query {
        #[arg(value_name = "VIEW | SQL")]
        target: String,
    },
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
pub enum MachineCommand {
    /// Write machine.toml from answers read on the terminal.
    Setup {
        /// Replace the file when it exists.
        #[arg(long)]
        force: bool,
    },
    /// Print machine.toml, checked against agent.toml.
    Show,
}

#[derive(Debug, Subcommand)]
pub enum RunnerCommand {
    /// Claim jobs for the free slots of machine.toml and run them until interrupted: the
    /// first interrupt stops claiming and lets sessions end, the second ends them now.
    Start,
}

#[derive(Debug, Subcommand)]
pub enum RulesCommand {
    /// What each rule would do now, one line for each proposal; writes nothing.
    Check,
}

/// Whether `agents` writes `AGENTS.md`: `file` without `--check`, which the trailing words
/// may hold when it comes after the first word.
fn writes_file(check: bool, words: &[String]) -> bool {
    !check
        && words.first().is_some_and(|word| word == "file")
        && !words.iter().any(|word| word == "--check")
}

impl Command {
    /// Whether this command writes (DEC-0035), so that a malformed role marker is
    /// refused before it runs. One exhaustive match: a new command must be classed here.
    pub fn writes(&self) -> bool {
        match self {
            Command::Init
            | Command::Project { .. }
            | Command::Login { .. }
            | Command::Checks
            | Command::Run { .. }
            | Command::Replay { .. }
            | Command::Worktree { .. }
            | Command::Runner { .. }
            | Command::Finish { .. }
            | Command::Answer { .. } => true,
            Command::Agents { check, words } => writes_file(*check, words),
            Command::Machine { command } => matches!(command, MachineCommand::Setup { .. }),
            Command::List { .. }
            | Command::Doctor
            | Command::Show { .. }
            | Command::Search { .. }
            | Command::Diff { .. }
            | Command::Notes { .. }
            | Command::Log { .. }
            | Command::Logs { .. }
            | Command::Start { .. }
            | Command::Instructions { .. } => false,
            Command::Decision(command) => match command {
                DecisionCommand::Propose { .. }
                | DecisionCommand::Redraft { .. }
                | DecisionCommand::Accept { .. }
                | DecisionCommand::Reject { .. }
                | DecisionCommand::Supersede { .. } => true,
            },
            Command::Research(command) => match command {
                ResearchCommand::New { .. } => true,
                ResearchCommand::Show { .. } | ResearchCommand::List { .. } => false,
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
                | DriveCommand::Watch { .. }
                | DriveCommand::Caps { .. } => true,
                DriveCommand::Status { .. } => false,
            },
            Command::Bench(command) => match command {
                BenchCommand::New { .. }
                | BenchCommand::Drop { .. }
                | BenchCommand::Feedback { .. }
                | BenchCommand::Workshop { .. }
                | BenchCommand::Choose { .. } => true,
                BenchCommand::List { .. } | BenchCommand::Show { .. } => false,
            },
            Command::Question(command) => match command {
                QuestionCommand::Ask { .. }
                | QuestionCommand::Answer { .. }
                | QuestionCommand::Contradict { .. }
                | QuestionCommand::Decline { .. } => true,
            },
            Command::Rules(command) => match command {
                RulesCommand::Check => false,
            },
            // The warehouse is outside the store and the repository.
            Command::Events(command) => match command {
                EventsCommand::Query { .. } => false,
            },
            Command::Settings(command) => match command {
                SettingsCommand::Set { .. } => true,
                SettingsCommand::Show => false,
            },
            Command::Pitch(command) => match command {
                PitchCommand::List { .. } | PitchCommand::Show { .. } => false,
                PitchCommand::New { .. }
                | PitchCommand::Explore { .. }
                | PitchCommand::Shape { .. }
                | PitchCommand::Drop { .. }
                | PitchCommand::Bet { .. } => true,
            },
            Command::Delivery(command) => match command {
                DeliveryCommand::List { .. } | DeliveryCommand::Show { .. } => false,
                DeliveryCommand::New { .. }
                | DeliveryCommand::Plan { .. }
                | DeliveryCommand::Start { .. }
                | DeliveryCommand::Review { .. }
                | DeliveryCommand::Done { .. }
                | DeliveryCommand::Abandon { .. } => true,
            },
            Command::Initiative(command) => match command {
                InitiativeCommand::List { .. } | InitiativeCommand::Show { .. } => false,
                InitiativeCommand::New { .. }
                | InitiativeCommand::Plan { .. }
                | InitiativeCommand::Start { .. }
                | InitiativeCommand::Review { .. }
                | InitiativeCommand::Achieve { .. }
                | InitiativeCommand::Drop { .. }
                | InitiativeCommand::Measure { .. }
                | InitiativeCommand::Retarget { .. } => true,
            },
            Command::Report(_) => false,
            Command::Check(command) => match command {
                CheckCommand::Mission { .. } => false,
            },
            Command::Note(command) => match command {
                NoteCommand::Write(_)
                | NoteCommand::Obsolete { .. }
                | NoteCommand::MoveToProject { .. } => true,
            },
            Command::Ticket(command) => match command {
                TicketCommand::List(_) | TicketCommand::Show { .. } => false,
                TicketCommand::New(_)
                | TicketCommand::Accept { .. }
                | TicketCommand::Wontdo { .. }
                | TicketCommand::Recommend { .. }
                | TicketCommand::Refuse { .. }
                | TicketCommand::Duplicate { .. } => true,
            },
        }
    }
}

impl Command {
    /// Whether the triage agent may run this command (DEC-0114): every command that does not
    /// write, `delivery new` and `question ask`. One exhaustive match beside
    /// [`Command::writes`]: a new writing command is refused to the triage agent until it is
    /// classed here.
    pub fn triage_may(&self) -> bool {
        match self {
            Command::Init
            | Command::Project { .. }
            | Command::Login { .. }
            | Command::Checks
            | Command::Run { .. }
            | Command::Replay { .. }
            | Command::Worktree { .. }
            | Command::Runner { .. }
            | Command::Answer { .. } => false,
            Command::Agents { check, words } => !writes_file(*check, words),
            Command::Machine { command } => matches!(command, MachineCommand::Show),
            Command::List { .. }
            | Command::Doctor
            | Command::Show { .. }
            | Command::Search { .. }
            | Command::Diff { .. }
            | Command::Notes { .. }
            | Command::Log { .. }
            | Command::Logs { .. }
            | Command::Start { .. }
            | Command::Finish { .. }
            | Command::Instructions { .. } => true,
            Command::Decision(command) => match command {
                DecisionCommand::Propose { .. }
                | DecisionCommand::Redraft { .. }
                | DecisionCommand::Accept { .. }
                | DecisionCommand::Reject { .. }
                | DecisionCommand::Supersede { .. } => false,
            },
            Command::Research(command) => match command {
                ResearchCommand::Show { .. } | ResearchCommand::List { .. } => true,
                ResearchCommand::New { .. } => false,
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
                | DriveCommand::Watch { .. }
                | DriveCommand::Caps { .. } => false,
                DriveCommand::Status { .. } => true,
            },
            // The triage agent asks benches (DEC-0075) and reads them; dropping one is the asker's.
            Command::Bench(command) => match command {
                BenchCommand::New { .. }
                | BenchCommand::List { .. }
                | BenchCommand::Show { .. } => true,
                BenchCommand::Drop { .. }
                | BenchCommand::Feedback { .. }
                | BenchCommand::Workshop { .. }
                | BenchCommand::Choose { .. } => false,
            },
            Command::Question(command) => match command {
                QuestionCommand::Ask { .. } => true,
                QuestionCommand::Answer { .. }
                | QuestionCommand::Contradict { .. }
                | QuestionCommand::Decline { .. } => false,
            },
            Command::Rules(command) => match command {
                RulesCommand::Check => true,
            },
            Command::Events(command) => match command {
                EventsCommand::Query { .. } => true,
            },
            Command::Settings(command) => match command {
                SettingsCommand::Show => true,
                SettingsCommand::Set { .. } => false,
            },
            // The triage agent writes a draft delivery (DEC-0063) and proposes no plan. Every move
            // and every initiative write it may attempt is the server's to refuse, whose
            // failure says why.
            Command::Pitch(command) => match command {
                PitchCommand::List { .. } | PitchCommand::Show { .. } => true,
                PitchCommand::New { .. }
                | PitchCommand::Explore { .. }
                | PitchCommand::Shape { .. }
                | PitchCommand::Drop { .. }
                | PitchCommand::Bet { .. } => false,
            },
            Command::Delivery(command) => match command {
                DeliveryCommand::List { .. }
                | DeliveryCommand::Show { .. }
                | DeliveryCommand::New { .. }
                | DeliveryCommand::Start { .. }
                | DeliveryCommand::Review { .. }
                | DeliveryCommand::Done { .. }
                | DeliveryCommand::Abandon { .. } => true,
                DeliveryCommand::Plan { .. } => false,
            },
            Command::Initiative(command) => match command {
                InitiativeCommand::List { .. }
                | InitiativeCommand::Show { .. }
                | InitiativeCommand::New { .. }
                | InitiativeCommand::Start { .. }
                | InitiativeCommand::Review { .. }
                | InitiativeCommand::Achieve { .. }
                | InitiativeCommand::Drop { .. }
                | InitiativeCommand::Measure { .. }
                | InitiativeCommand::Retarget { .. } => true,
                InitiativeCommand::Plan { .. } => false,
            },
            // Friction is the triage agent's to report too.
            Command::Report(_) => true,
            Command::Check(command) => match command {
                CheckCommand::Mission { .. } => true,
            },
            Command::Note(command) => match command {
                NoteCommand::Write(_)
                | NoteCommand::Obsolete { .. }
                | NoteCommand::MoveToProject { .. } => false,
            },
            // The triage agent leaves triage only where the gate's policy lets it, which the
            // server reads (DEC-0074, DEC-0065); it writes no ticket.
            Command::Ticket(command) => match command {
                TicketCommand::List(_)
                | TicketCommand::Show { .. }
                | TicketCommand::Accept { .. }
                | TicketCommand::Wontdo { .. }
                | TicketCommand::Recommend { .. }
                | TicketCommand::Duplicate { .. } => true,
                TicketCommand::New(_) | TicketCommand::Refuse { .. } => false,
            },
        }
    }
}

/// What `note write` takes: the trap that remains until the Architecture holds pitfalls
/// (DEC-0067), and the tickets (DEC-0065) the four retired note types became, which it
/// keeps writing beside `ticket new`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum NoteType {
    Debt,
    Defect,
    Risk,
    Trap,
    Alert,
    Task,
    Request,
}

/// The types the ticket listing reads: those of `note write`, and the question
/// (DEC-0049), which is asked with `question ask`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ListedType {
    Debt,
    Defect,
    Risk,
    Trap,
    Alert,
    Question,
    Task,
    Request,
}

impl ListedType {
    /// The type of `note write` it is, none for the question.
    pub const fn note(self) -> Option<NoteType> {
        match self {
            ListedType::Debt => Some(NoteType::Debt),
            ListedType::Defect => Some(NoteType::Defect),
            ListedType::Risk => Some(NoteType::Risk),
            ListedType::Trap => Some(NoteType::Trap),
            ListedType::Alert => Some(NoteType::Alert),
            ListedType::Task => Some(NoteType::Task),
            ListedType::Request => Some(NoteType::Request),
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
    /// delivery.
    #[arg(long, value_name = "SCOPE", allow_hyphen_values = true)]
    pub scope: Option<String>,
    /// Only the notes with a code link that one of this mission's touches matches.
    #[arg(long = "for", value_name = "MIS-ID", allow_hyphen_values = true)]
    pub mission: Option<String>,
    /// Every ticket type: urgent, high, medium or low.
    #[arg(long, value_name = "PRIORITY", allow_hyphen_values = true)]
    pub priority: Option<String>,
    /// Debt, defect and task: XS, S, M, L or XL.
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
    /// debt, defect, risk, alert, task, request or trap.
    #[arg(value_name = "TYPE")]
    pub kind: NoteType,
    /// One line, at most 120 characters.
    #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
    pub title: String,
    /// Several lines, at most 2048 bytes.
    #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
    pub body: Option<String>,
    /// project, or the identifier of a mission or of an active delivery.
    #[arg(long, value_name = "SCOPE", allow_hyphen_values = true)]
    pub scope: String,
    /// An identifier, `<DRV-ID>:<PATH>` or `<PATH>@<COMMIT>`; repeat it for more.
    #[arg(long = "link", value_name = "LINK", allow_hyphen_values = true)]
    pub links: Vec<String>,
    /// Every ticket type: urgent, high, medium or low.
    #[arg(long, value_name = "PRIORITY", allow_hyphen_values = true)]
    pub priority: Option<String>,
    /// Debt, defect and task: XS, S, M, L or XL.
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
    /// Write a trap or a ticket, at a scope, from an agent session or as the human.
    Write(NoteWrite),
    /// Set a trap obsolete, with the reason.
    Obsolete {
        #[arg(value_name = "ID")]
        id: String,
        #[arg(value_name = "REASON", allow_hyphen_values = true)]
        reason: String,
    },
    /// Move a trap to the project scope.
    MoveToProject {
        #[arg(value_name = "ID")]
        id: String,
    },
}

/// The six ticket types (DEC-0065), as `ticket new` and `ticket list` name them. The words
/// `defect` and `alert` are the ones `note write` said, which still work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum TicketKind {
    #[value(alias = "defect")]
    Bug,
    #[value(alias = "alert")]
    Incident,
    Risk,
    Debt,
    Task,
    Request,
}

impl TicketKind {
    /// The type of `note write` and `notes` it is.
    pub const fn listed(self) -> ListedType {
        match self {
            TicketKind::Bug => ListedType::Defect,
            TicketKind::Incident => ListedType::Alert,
            TicketKind::Risk => ListedType::Risk,
            TicketKind::Debt => ListedType::Debt,
            TicketKind::Task => ListedType::Task,
            TicketKind::Request => ListedType::Request,
        }
    }

    pub const fn note(self) -> NoteType {
        match self {
            TicketKind::Bug => NoteType::Defect,
            TicketKind::Incident => NoteType::Alert,
            TicketKind::Risk => NoteType::Risk,
            TicketKind::Debt => NoteType::Debt,
            TicketKind::Task => NoteType::Task,
            TicketKind::Request => NoteType::Request,
        }
    }
}

/// What `ticket list` takes: the filters of `notes`, on tickets only.
#[derive(Debug, Args)]
pub struct TicketList {
    /// Every status, not only the live ones.
    #[arg(long, conflicts_with = "status")]
    pub all: bool,
    /// Only the tickets in this status: triage, backlog, shaping, planned, in_progress,
    /// done or wont_do.
    #[arg(long, value_name = "STATUS", allow_hyphen_values = true)]
    pub status: Option<String>,
    /// Only the tickets of this type.
    #[arg(long = "type", value_name = "TYPE")]
    pub kind: Option<TicketKind>,
    /// Only the tickets at this scope: project, or the identifier of a mission or of a
    /// delivery.
    #[arg(long, value_name = "SCOPE", allow_hyphen_values = true)]
    pub scope: Option<String>,
    /// Only the tickets with a code link that one of this mission's touches matches.
    #[arg(long = "for", value_name = "MIS-ID", allow_hyphen_values = true)]
    pub mission: Option<String>,
    /// Urgent, high, medium or low.
    #[arg(long, value_name = "PRIORITY", allow_hyphen_values = true)]
    pub priority: Option<String>,
    /// Bug, debt and task: XS, S, M, L or XL.
    #[arg(long, value_name = "EFFORT", allow_hyphen_values = true)]
    pub effort: Option<String>,
    /// Bug and risk: critical, high, medium or low.
    #[arg(long, value_name = "SEVERITY", allow_hyphen_values = true)]
    pub severity: Option<String>,
    /// Bug: reproduced or read only.
    #[arg(long, value_name = "EVIDENCE", allow_hyphen_values = true)]
    pub evidence: Option<String>,
    /// Bug and risk: normal use, plausible misuse or crafted.
    #[arg(long, value_name = "ACTOR", allow_hyphen_values = true)]
    pub actor: Option<String>,
    /// Incident: warning or critical.
    #[arg(long, value_name = "LEVEL", allow_hyphen_values = true)]
    pub level: Option<String>,
}

impl TicketList {
    /// The filters as `notes` takes them.
    pub fn notes(&self) -> NotesArgs {
        NotesArgs {
            all: self.all,
            status: self.status.clone(),
            kind: self.kind.map(TicketKind::listed),
            scope: self.scope.clone(),
            mission: self.mission.clone(),
            priority: self.priority.clone(),
            effort: self.effort.clone(),
            severity: self.severity.clone(),
            evidence: self.evidence.clone(),
            actor: self.actor.clone(),
            level: self.level.clone(),
            blocking: None,
        }
    }
}

/// What `ticket new` takes: the options of `note write` for a ticket.
#[derive(Debug, Args)]
pub struct TicketNew {
    /// bug, incident, risk, debt, task or request.
    #[arg(value_name = "TYPE")]
    pub kind: TicketKind,
    /// One line, at most 120 characters.
    #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
    pub title: String,
    /// Several lines, at most 2048 bytes.
    #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
    pub body: Option<String>,
    /// project, or the identifier of a mission or of an active delivery.
    #[arg(long, value_name = "SCOPE", allow_hyphen_values = true)]
    pub scope: String,
    /// An identifier, `<DRV-ID>:<PATH>` or `<PATH>@<COMMIT>`; repeat it for more.
    #[arg(long = "link", value_name = "LINK", allow_hyphen_values = true)]
    pub links: Vec<String>,
    /// Urgent, high, medium or low; medium when it is not given.
    #[arg(long, value_name = "PRIORITY", allow_hyphen_values = true)]
    pub priority: Option<String>,
    /// Bug, debt and task: XS, S, M, L or XL.
    #[arg(long, value_name = "EFFORT", allow_hyphen_values = true)]
    pub effort: Option<String>,
    /// Bug and risk: critical, high, medium or low.
    #[arg(long, value_name = "SEVERITY", allow_hyphen_values = true)]
    pub severity: Option<String>,
    /// Bug: reproduced or read only.
    #[arg(long, value_name = "EVIDENCE", allow_hyphen_values = true)]
    pub evidence: Option<String>,
    /// Bug and risk: normal use, plausible misuse or crafted.
    #[arg(long, value_name = "ACTOR", allow_hyphen_values = true)]
    pub actor: Option<String>,
    /// Incident: warning or critical.
    #[arg(long, value_name = "LEVEL", allow_hyphen_values = true)]
    pub level: Option<String>,
}

impl TicketNew {
    /// The write `note write` makes of it.
    pub fn note(&self) -> NoteWrite {
        NoteWrite {
            kind: self.kind.note(),
            title: self.title.clone(),
            body: self.body.clone(),
            scope: self.scope.clone(),
            links: self.links.clone(),
            priority: self.priority.clone(),
            effort: self.effort.clone(),
            severity: self.severity.clone(),
            evidence: self.evidence.clone(),
            actor: self.actor.clone(),
            level: self.level.clone(),
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum TicketCommand {
    /// The tickets, with filters: the live ones by default.
    List(TicketList),
    /// One ticket, as `show` prints it.
    Show {
        #[arg(value_name = "ID")]
        id: String,
    },
    /// Write a ticket: in the backlog when the human writes it, in triage when an agent
    /// does.
    New(TicketNew),
    /// Move a ticket out of triage into the backlog. The human's gate; the triage agent passes
    /// it where the policy of `gate.triage-ticket` lets it (DEC-0074).
    Accept {
        #[arg(value_name = "ID")]
        id: String,
    },
    /// Set a ticket in triage or in the backlog to won't do, with the reason. The same gate
    /// as `accept`.
    Wontdo {
        #[arg(value_name = "ID")]
        id: String,
        #[arg(value_name = "REASON", allow_hyphen_values = true)]
        reason: String,
    },
    /// Set a ticket in triage or in the backlog to won't do as a duplicate of another ticket
    /// of the same type. The same gate as `wontdo`.
    Duplicate {
        #[arg(value_name = "ID")]
        id: String,
        #[arg(value_name = "TICKET")]
        of: String,
    },
    /// Refuse the triage agent's recommendation, as the human: it is cleared and not made
    /// again.
    Refuse {
        #[arg(value_name = "ID")]
        id: String,
    },
    /// Write the triage agent's advice on a ticket in triage; it moves nothing. The gate
    /// `gate.triage-ticket` decides when the advice passes (DEC-0114).
    Recommend {
        #[arg(value_name = "ID")]
        id: String,
        #[command(subcommand)]
        advice: RecommendAdvice,
    },
}

/// What `ticket recommend` advises.
#[derive(Debug, Subcommand)]
pub enum RecommendAdvice {
    /// Move the ticket to the backlog with this priority.
    Accept {
        /// Urgent, high, medium or low.
        #[arg(long, value_name = "PRIORITY", allow_hyphen_values = true)]
        priority: String,
    },
    /// Set the ticket aside, with the reason.
    Wontdo {
        #[arg(long, value_name = "REASON", allow_hyphen_values = true)]
        reason: String,
    },
    /// Set the ticket aside as a duplicate of another ticket of the same type.
    Duplicate {
        #[arg(value_name = "TICKET")]
        of: String,
    },
}

/// What a bench decides about.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum BenchKindArg {
    Tech,
    Product,
    Process,
}

impl BenchKindArg {
    pub const fn kind(self) -> minifactory_model::bench::BenchKind {
        match self {
            BenchKindArg::Tech => minifactory_model::bench::BenchKind::Tech,
            BenchKindArg::Product => minifactory_model::bench::BenchKind::Product,
            BenchKindArg::Process => minifactory_model::bench::BenchKind::Process,
        }
    }
}

#[derive(Debug, Subcommand)]
pub enum BenchCommand {
    /// Ask a bench: a problem for the `bench` agent to take through research, tries and a
    /// workshop. The human, the product role or the triage agent asks.
    New {
        /// One line.
        #[arg(value_name = "TITLE", allow_hyphen_values = true)]
        title: String,
        #[arg(long, value_enum)]
        kind: BenchKindArg,
        /// The problem, in a few lines.
        #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
        problem: String,
        /// What it is for: a pitch, a mission or a feature.
        #[arg(long = "for", value_name = "ID")]
        serves: Option<String>,
    },
    /// List the benches.
    List {
        /// Keep only the benches in this state.
        #[arg(long, value_name = "STATE")]
        state: Option<String>,
    },
    /// Show a bench with its stages, options, rounds and recommendation.
    Show {
        #[arg(value_name = "BEN-ID")]
        id: String,
    },
    /// Give a bench up, with a reason.
    Drop {
        #[arg(value_name = "BEN-ID")]
        id: String,
        #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
        reason: String,
    },
    /// Answer the workshop as the human, from the shell: what you said, and what it changed.
    /// A change sends the bench back to try; with none the agent recommends.
    Feedback {
        #[arg(value_name = "BEN-ID")]
        id: String,
        #[arg(value_name = "TEXT", allow_hyphen_values = true)]
        text: String,
        /// A criterion, an option or a must that changed, in a line.
        #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
        changed: Option<String>,
    },
    /// Read a bench in the workshop, and with `--said` answer it: for the human's own Claude.
    Workshop {
        #[arg(value_name = "BEN-ID")]
        id: String,
        /// The human's answer.
        #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
        said: Option<String>,
        /// What the answer changed, in a line.
        #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
        changed: Option<String>,
    },
    /// Choose an option of a recommended bench, as the human: writes a proposed decision whose
    /// gain, risk and size come from the measures. A tech bench with no delta given drafts the
    /// chosen library as adopted.
    Choose {
        #[arg(value_name = "BEN-ID")]
        id: String,
        /// The option to choose; the recommended one by default.
        #[arg(long, value_name = "NAME", allow_hyphen_values = true)]
        option: Option<String>,
        #[command(flatten)]
        delta: DeltaArgs,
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
        /// project, or the identifier of a mission or of an active delivery; an agent's own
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
        /// Where the answer goes: `local`, `decision` or a ticket identifier. Required.
        #[arg(long, value_name = "DESTINATION", allow_hyphen_values = true)]
        to: Option<String>,
    },
    /// Answer a question that went assumed, which replaces the assumption and sends back the
    /// missions that relied on it (DEC-0066). A human gate.
    Contradict {
        /// The question, QST-NNNN.
        id: String,
        #[arg(value_name = "TEXT", allow_hyphen_values = true)]
        text: String,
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
        /// project, delivery, mission or session (shared reads as project).
        #[arg(long)]
        scope: Scope,
        /// imposed or free.
        #[arg(long)]
        layout: Layout,
        /// A role that may save the drive; the scope's default writers when none is
        /// given (reviewer for project, author and reviewer for delivery).
        #[arg(long = "writer", value_name = "ROLE")]
        writers: Vec<Role>,
        /// A role that may restore the drive; everyone when none is given.
        #[arg(long = "reader", value_name = "ROLE")]
        readers: Vec<Role>,
        /// The active delivery a drive of scope delivery belongs to.
        #[arg(long, value_name = "DLV-ID")]
        delivery: Option<String>,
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
    /// Keep the drives under .minifactory/drives/ in step with the server until stopped:
    /// a file goes after a few quiet seconds, what others changed arrives, and what the
    /// server could not merge is written to .minifactory/conflicts.md (DEC-0117).
    Watch {
        /// The session the changes are made for; the runner's MINIFACTORY_SESSION by default.
        #[arg(long, value_name = "SES-ID")]
        session: Option<String>,
        /// The quiet time before a changed file is sent, in milliseconds. Three seconds
        /// by default.
        #[arg(long, hide = true, value_name = "MS")]
        quiet_ms: Option<u64>,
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

/// The drafts of a delta on the Product or the Architecture (DEC-0068, DEC-0070), applied in this order: adds, changes,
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
    /// `--end` draft the delta it applies to the Product or the Architecture when accepted.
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
pub enum ResearchCommand {
    /// Write a finding with the sources it rests on, as the caller: human or agent.
    New {
        /// benchmark, survey, study or watch: it sets how long the finding is trusted.
        #[arg(long, value_name = "KIND")]
        kind: String,
        #[arg(long, allow_hyphen_values = true)]
        title: String,
        /// What was found, in a few lines.
        #[arg(long, allow_hyphen_values = true)]
        finding: String,
        /// A page or document outside the repository, given once for each.
        #[arg(long = "web", value_name = "URL", allow_hyphen_values = true)]
        web: Vec<String>,
        /// A file or directory of the repository, given once for each.
        #[arg(long = "path", value_name = "PATH", allow_hyphen_values = true)]
        paths: Vec<String>,
        /// Another entity of the project, such as other research, given once for each.
        #[arg(long = "entry", value_name = "ID", allow_hyphen_values = true)]
        entries: Vec<String>,
    },
    /// One entry: its finding, its sources and the findings a recheck replaced.
    Show {
        #[arg(value_name = "RES-ID")]
        id: String,
    },
    /// The entries, with their kind, their age and whether they are stale and why.
    List {
        /// Only the stale ones.
        #[arg(long)]
        stale: bool,
    },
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
        /// A ticket the mission closes (DEC-0065); repeat it for more. The ticket follows
        /// the mission: planned, in progress, done.
        #[arg(long = "closes", value_name = "ID", allow_hyphen_values = true)]
        closes: Vec<String>,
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
    Deliveries,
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
            Kind::Deliveries => EntityKind::Delivery,
            Kind::Initiatives => EntityKind::Initiative,
        }
    }
}
