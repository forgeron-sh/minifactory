//! The `minifactory` command line. A thin layer: every rule is the model's and every ref
//! is read or written by the store; this binary parses, calls them and prints.

mod actor;
mod agents;
mod check;
mod checkpoints;
mod checks;
mod cli;
mod decision;
mod diff;
mod drive;
mod events;
mod failure;
mod fix;
mod form;
mod help;
mod init;
mod initiative;
mod instructions;
mod live;
mod logs;
mod merge;
mod milestone;
mod mission;
mod note;
mod notebook;
mod notes;
mod orchestrate;
mod output;
mod overview;
mod plan;
mod project;
mod question;
mod read;
mod report;
mod review;
mod rules;
mod run;
mod search;
mod session;
mod shown;
mod status;
mod time;
mod ui;
mod view;
mod worktree;
mod write;

// A project server started in the test process, for the tests that read or write state.
#[cfg(test)]
#[path = "../tests/support/mod.rs"]
mod support;

use std::ffi::OsString;
use std::process::ExitCode;

use clap::FromArgMatches;
use clap::error::ErrorKind;
use minifactory_model::Role;

use minifactory_cli::state;

use crate::actor::Actor;
use crate::cli::{
    CheckCommand, Cli, Command, DecisionCommand, DriveCommand, EventsCommand, FixCommand,
    InitiativeCommand, MilestoneCommand, MissionCommand, NoteCommand, QuestionCommand,
    ReviewCommand, RulesCommand,
};
use crate::failure::Failure;
use crate::output::Output;
use crate::question::Asking;

/// The exit code of a command line that cannot be parsed (DEC-0041).
const USAGE: u8 = 2;

fn main() -> ExitCode {
    run(std::env::args_os())
}

fn run(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    let args: Vec<OsString> = args.into_iter().collect();
    let given = args.clone();
    // Before parsing, so a usage error already speaks to its reader.
    form::init(args.iter().any(|arg| arg == "--json"));
    let mut command = help::command();
    let cli = match command
        .try_get_matches_from_mut(args)
        .and_then(|matches| Cli::from_arg_matches(&matches))
    {
        Ok(cli) => cli,
        Err(err) => {
            if let Some(failure) = note_word_refusal(&err, &given) {
                fail(&failure, false);
                return ExitCode::from(USAGE);
            }
            return usage(&err.format(&mut command));
        }
    };
    let json = cli.json || form::reader().form == form::Form::Json;
    // Only `run` has a count of missions to check; any other command passes as it is.
    if let Some(Command::Run {
        ids, step: true, ..
    }) = &cli.command
        && ids.len() != 1
    {
        let err = help::command().error(
            ErrorKind::WrongNumberOfValues,
            "--step takes exactly one MIS-ID",
        );
        return usage(&err);
    }
    let result = match cli.command {
        Some(command) => execute(command, json),
        // DEC-0098: the bare command opens the view on a terminal and prints the help
        // anywhere else, without reading the store. `--json` asks for printed output.
        None if !json && std::io::IsTerminal::is_terminal(&std::io::stdout()) => view::run(false),
        None => return bare_help(),
    };
    match result {
        Ok(output) => print(&output, json),
        Err(err) => fail(&Failure::from_error(&err), json),
    }
}

/// What `minifactory --help` prints, for the command with no subcommand.
fn bare_help() -> ExitCode {
    let mut command = help::command();
    match command.try_get_matches_from_mut(["minifactory", "--help"]) {
        Err(err) => usage(&err.format(&mut command)),
        // `--help` always ends in a help error; with anything else there is nothing to print.
        Ok(_) => ExitCode::SUCCESS,
    }
}

fn execute(command: Command, json: bool) -> anyhow::Result<Output> {
    // DEC-0035: a malformed role marker is refused before any command that writes.
    if command.writes() {
        let actor = Actor::from_env()?;
        // Before the store is opened: the closed list of what the steward writes is
        // `Command::steward_may` (DEC-0051).
        if actor == Actor::Agent(Role::Steward) && !command.steward_may() {
            return Err(steward_refusal(&command_words()).into());
        }
    }
    match command {
        Command::Init => init::run(),
        Command::Project { command } => match command {
            cli::ProjectCommand::Add { url } => project::add(&url),
            cli::ProjectCommand::Export { dir } => project::export(&dir),
            cli::ProjectCommand::Import { dir } => project::import(&dir),
        },
        Command::Login { url } => project::login(&url),
        Command::List {
            kind,
            state,
            mission,
        } => read::list(kind.entity(), state.as_deref(), mission.as_deref(), json),
        Command::Show { id } => read::show(&id),
        Command::Search { text, kind } => search::run(&text, kind.map(cli::Kind::entity)),
        Command::Diff { id, from, to } => diff::run(&id, from, to),
        Command::Notebook { mission, all } => notebook::run(mission.as_deref(), all),
        Command::Notes(args) => notes::run(&args, json),
        Command::Log { id } => read::log(id.as_deref()),
        Command::Logs { id, lines, follow } => logs::run(&id, lines, follow, json),
        Command::Agents { check, words } => agents::run(check, &words),
        Command::Status => status::run(),
        Command::Instructions { role } => instructions::run(role),
        Command::View { all: true, .. } => overview::run(json),
        Command::View {
            read_only,
            all: false,
        } => view::run(read_only),
        Command::Answer { id, text } => question::answer(&id, &text),
        Command::Checks => checks::run(),
        Command::Check(CheckCommand::Mission { id, base }) => check::mission(&id, base.as_deref()),
        Command::Run {
            steward: true,
            timeout,
            dry_run,
            ..
        } => run::run_steward(&run::StewardRequest { timeout, dry_run }),
        Command::Run {
            ids,
            step,
            timeout,
            dry_run,
            launch,
            steward: false,
        } => match launch {
            Some(role) => match run::require_launcher(&ids).map(|()| ids.as_slice()) {
                Err(refusal) => Err(refusal.into()),
                Ok([id]) => run::run(&run::Request {
                    mission: id,
                    role,
                    timeout,
                    dry_run,
                    warn_outside: true,
                }),
                Ok(_) => Err(Failure::new(
                    "cannot launch a session",
                    "it takes exactly one mission",
                    Some("minifactory run <MIS-ID> --step".to_owned()),
                )
                .usage_error()
                .into()),
            },
            None => orchestrate::carry_missions(&orchestrate::Carry {
                ids: &ids,
                step,
                dry_run,
                timeout,
                json,
            }),
        },
        Command::Worktree { id, remove } => worktree::run(&id, remove),
        Command::Merge { id } => merge::run(&id),
        Command::Orchestrate { timeout } => {
            orchestrate::run(&orchestrate::Request { timeout, json })
        }
        Command::Decision(command) => match command {
            DecisionCommand::Propose {
                title,
                body,
                template,
                delta,
            } => decision::propose(&title, &body, &template, &delta),
            DecisionCommand::Redraft { id, delta } => decision::redraft(&id, &delta),
            DecisionCommand::Accept { id } => decision::accept(&id),
            DecisionCommand::Reject { id } => decision::reject(&id),
            DecisionCommand::Supersede { id, by } => decision::supersede(&id, &by),
        },
        Command::Initiative(command) => match command {
            InitiativeCommand::New { title, goal, links } => initiative::new(&title, &goal, &links),
            InitiativeCommand::Activate { id } => initiative::activate(&id),
            InitiativeCommand::Done { id } => initiative::done(&id),
            InitiativeCommand::Abandon { id } => initiative::abandon(&id),
            InitiativeCommand::Show { id } => read::show(&id),
            InitiativeCommand::List => {
                read::list(minifactory_model::EntityKind::Initiative, None, None, json)
            }
        },
        Command::Mission(command) => match command {
            MissionCommand::New { from } => mission::new(&from),
            MissionCommand::Ready { id } => mission::ready(&id),
            MissionCommand::Resolve { id, resolution } => {
                mission::resolve(&id, resolution.resolution())
            }
            MissionCommand::Hold { id, reason, next } => mission::hold(&id, &reason, &next),
            MissionCommand::Release { id } => mission::release(&id),
            MissionCommand::Abandon { id } => mission::abandon(&id),
        },
        Command::Milestone(command) => match command {
            MilestoneCommand::Start { id } => milestone::start(&id),
            MilestoneCommand::TestsWritten { id, files } => milestone::tests_written(&id, &files),
            MilestoneCommand::ImplementationDone { id, files } => {
                milestone::implementation_done(&id, &files)
            }
            MilestoneCommand::Done { id } => milestone::done(&id),
        },
        Command::Review(command) => match command {
            ReviewCommand::Valid { id } => review::valid(&id),
            ReviewCommand::NotValid { id, findings } => review::not_valid(&id, &findings),
        },
        Command::Fix(command) => match command {
            FixCommand::Start { id } => fix::start(&id),
            FixCommand::Done { id } => fix::done(&id),
        },
        Command::Drive(command) => match command {
            DriveCommand::Create {
                name,
                scope,
                layout,
                writers,
                readers,
                initiative,
                session,
            } => drive::create(
                &name,
                scope,
                layout,
                writers,
                readers,
                initiative.as_deref(),
                session.as_deref(),
            ),
            DriveCommand::Save { id, message } => drive::save(&id, message.as_deref()),
            DriveCommand::Restore { id } => drive::restore(&id),
            DriveCommand::Status { id } => drive::status(&id),
            DriveCommand::Clean { id } => drive::clean(id.as_deref()),
            DriveCommand::Caps { id, bytes, files } => drive::caps(&id, bytes, files),
        },
        Command::Question(command) => match command {
            QuestionCommand::Ask {
                text,
                options,
                scope,
                links,
                blocking,
                assumption,
            } => question::ask(&Asking {
                text,
                options,
                scope,
                links,
                blocking,
                assumption,
            }),
            QuestionCommand::Answer {
                id,
                text,
                from_record,
            } => question::answer_from_record(&id, &text, &from_record),
            QuestionCommand::Decline { id, reason } => question::decline(&id, &reason),
        },
        Command::Rules(command) => match command {
            RulesCommand::Check => rules::check(),
        },
        Command::Events(command) => match command {
            EventsCommand::Query { target } => events::query(&target),
            EventsCommand::Ingest => events::ingest(),
        },
        Command::Report(args) => report::run(&args),
        Command::Note(command) => match command {
            NoteCommand::Write(args) => note::write(&args),
            NoteCommand::Claim { id, link } => note::claim(&id, &link),
            NoteCommand::Fix { id } => note::fix(&id),
            NoteCommand::Mitigate { id } => note::mitigate(&id),
            NoteCommand::Obsolete { id, reason } => note::obsolete(&id, &reason),
            NoteCommand::Archive { id } => note::archive(&id),
            NoteCommand::MoveToProject { id } => note::move_to_project(&id),
            NoteCommand::Accept { id } => note::accept(&id),
            NoteCommand::Acknowledge { id } => note::acknowledge(&id),
            NoteCommand::Close { id } => note::close(&id),
            NoteCommand::Import { dry_run } => note::import(dry_run),
        },
    }
}

/// The words of the command line that name the command, as the user typed them: the
/// subcommand path, read from the parser's own tree.
fn command_words() -> String {
    let root = help::command();
    let mut current = &root;
    let mut words = Vec::new();
    for arg in std::env::args_os().skip(1) {
        let Some(arg) = arg.to_str() else { continue };
        if arg.starts_with('-') {
            continue;
        }
        let Some(next) = current.find_subcommand(arg) else {
            break;
        };
        words.push(arg.to_owned());
        current = next;
    }
    words.join(" ")
}

/// The refusal of a command the steward may not run: the steward's writes are closed.
fn steward_refusal(command: &str) -> Failure {
    Failure::new(
        format!("cannot run minifactory {command} as agent:steward"),
        "the steward writes only draft initiatives and non-blocking questions at the project (DEC-0051)",
        Some(format!(
            "the human runs minifactory {command}, or the role that owns it does"
        )),
    )
    .refused()
}

/// The refusal of a note type given to `list` or `search --type`, which read the other
/// types: it names `notes --type` (DEC-0053). Read from the parser's own context, not from
/// its text; none for any other refusal.
fn note_word_refusal(err: &clap::Error, args: &[OsString]) -> Option<Failure> {
    use clap::error::{ContextKind, ContextValue};
    if err.kind() != ErrorKind::InvalidValue {
        return None;
    }
    let command = args
        .iter()
        .skip(1)
        .filter_map(|arg| arg.to_str())
        .find(|arg| !arg.starts_with('-'))?;
    if !matches!(command, "list" | "search") {
        return None;
    }
    let Some(ContextValue::String(word)) = err.get(ContextKind::InvalidValue) else {
        return None;
    };
    let singular = match word.as_str() {
        "debt" | "debts" => "debt",
        "defect" | "defects" => "defect",
        "risk" | "risks" => "risk",
        "note" | "notes" => "note",
        "trap" | "traps" => "trap",
        "alert" | "alerts" => "alert",
        _ => return None,
    };
    Some(
        Failure::new(
            format!("cannot {command} {word}"),
            format!("{word} is a note type, which {command} does not read"),
            Some(format!("minifactory notes --type {singular}")),
        )
        .usage_error(),
    )
}

/// Help and version go to stdout with code 0; any other parse error is one line.
fn usage(err: &clap::Error) -> ExitCode {
    match err.kind() {
        ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
            let written = output::print(err.to_string());
            // A closed pipe is an end like any other write error here: code 1, no panic.
            if written.is_ok() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        // clap's enum is not exhaustive: every other kind is a usage error.
        _ => {
            fail(&Failure::usage(err), false);
            ExitCode::from(USAGE)
        }
    }
}

fn print(output: &Output, json: bool) -> ExitCode {
    let form = if json {
        form::Form::Json
    } else {
        form::reader().form
    };
    let text = output.render(form);
    let written = output::print(&text);
    for warning in output.warnings() {
        output::say(&output::warning_text(warning));
    }
    match (written, output.failure()) {
        (Ok(()), None) => output.code().map_or(ExitCode::SUCCESS, ExitCode::from),
        (Ok(()), Some(failure)) => {
            output::say(&output::failure_text(failure));
            output
                .code()
                .map_or(ExitCode::from(failure.code()), ExitCode::from)
        }
        // Nowhere left to say it: a closed pipe or a full disk.
        (Err(_), _) => ExitCode::FAILURE,
    }
}

/// One line on stderr, and with `--json` the same failure as one value on stdout.
fn fail(failure: &Failure, json: bool) -> ExitCode {
    output::say(&output::failure_text(failure));
    if json && output::print(format!("{}\n", failure.json())).is_err() {
        return ExitCode::FAILURE;
    }
    ExitCode::from(failure.code())
}
