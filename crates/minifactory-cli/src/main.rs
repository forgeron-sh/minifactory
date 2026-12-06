//! The `minifactory` command line. A thin layer: every rule is the model's and every ref
//! is read or written by the store; this binary parses, calls them and prints.

mod actor;
mod agents;
mod bench;
mod check;
mod checkpoints;
mod checks;
mod cli;
mod decision;
mod delivery;
mod diff;
mod doctor;
mod drive;
mod events;
mod failure;
mod finish;
mod fix;
mod form;
mod help;
mod init;
mod initiative;
mod instructions;
mod live;
mod logs;
mod machine;
mod milestone;
mod mission;
mod note;
mod notes;
mod orchestrate;
mod output;
mod overview;
mod pitch;
mod plan;
mod project;
mod question;
mod read;
mod replay;
mod report;
mod research;
mod review;
mod rules;
mod run;
mod runner;
mod search;
mod session;
mod settings;
mod shown;
mod start;
mod status;
mod ticket;
mod time;
mod ui;
mod view;
mod watch;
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
    BenchCommand, CheckCommand, Cli, Command, DecisionCommand, DriveCommand, EventsCommand,
    FixCommand, MilestoneCommand, MissionCommand, NoteCommand, QuestionCommand, ResearchCommand,
    ReviewCommand, RulesCommand, TicketCommand,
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
    let result = match cli.command {
        Some(command) => execute(command, json),
        // DEC-0110: the bare command is the factory: its view on a terminal, what the
        // inbox prints anywhere else, the projects of projects.toml outside a project.
        None => bare(json),
    };
    match result {
        Ok(output) => print(&output, json),
        Err(err) => fail(&Failure::from_error(&err), json),
    }
}

/// The command with no subcommand (DEC-0110).
fn bare(json: bool) -> anyhow::Result<Output> {
    if !init::in_project() {
        return overview::run(json);
    }
    if !json && std::io::IsTerminal::is_terminal(&std::io::stdout()) {
        view::run(false)
    } else {
        status::run()
    }
}

fn execute(command: Command, json: bool) -> anyhow::Result<Output> {
    // DEC-0035: a malformed role marker is refused before any command that writes.
    if command.writes() {
        let actor = Actor::from_env()?;
        // Before the store is opened: the closed list of what the triage agent writes is
        // `Command::triage_may` (DEC-0114).
        if actor == Actor::Agent(Role::Triage) && !command.triage_may() {
            return Err(triage_refusal(&command_words()).into());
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
        Command::Machine { command } => match command {
            cli::MachineCommand::Setup { force } => machine::setup(force),
            cli::MachineCommand::Show => machine::show(),
        },
        Command::Doctor => doctor::run(),
        Command::Runner { command } => match command {
            cli::RunnerCommand::Start => runner::start::start(),
        },
        Command::List {
            kind,
            state,
            mission,
        } => read::list(kind.entity(), state.as_deref(), mission.as_deref(), json),
        Command::Show { id } => read::show(&id),
        Command::Search { text, kind } => search::run(&text, kind.map(cli::Kind::entity)),
        Command::Diff { id, from, to } => diff::run(&id, from, to),
        Command::Notes { .. } => notes::retired(),
        Command::Log { id } => read::log(id.as_deref()),
        Command::Logs { id, lines, follow } => logs::run(&id, lines, follow, json),
        // The words swallow every flag after the first, so the ones this command knows are
        // taken back out.
        Command::Agents { check, words } => {
            let check = check || words.iter().any(|word| word == "--check");
            let words: Vec<String> = words
                .into_iter()
                .filter(|word| word != "--check" && word != "--json")
                .collect();
            agents::run(check, &words)
        }
        Command::Replay {
            case,
            instructions,
            model,
        } => replay::run(&case, &instructions, &model),
        Command::Instructions { role } => instructions::run(role),
        Command::Start { id, refresh, role } => start::run(&id, refresh, role),
        Command::Finish { session } => finish::run(session.as_deref()),
        Command::Answer { id, text, to } => question::answer_to(&id, &text, to.as_deref()),
        Command::Checks => checks::run(),
        Command::Check(CheckCommand::Mission { id, base }) => check::mission(&id, base.as_deref()),
        Command::Run { ids, triage } => run::request(&ids, triage),
        Command::Worktree { id, remove } => worktree::run(&id, remove),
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
        Command::Research(command) => match command {
            ResearchCommand::New {
                kind,
                title,
                finding,
                web,
                paths,
                entries,
            } => research::new(&kind, &title, &finding, &web, &paths, &entries),
            ResearchCommand::Show { id } => read::show(&id),
            ResearchCommand::List { stale } => research::list(stale),
        },
        Command::Mission(command) => match command {
            MissionCommand::New { from, closes } => mission::new(&from, &closes),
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
                delivery,
                session,
            } => drive::create(
                &name,
                scope,
                layout,
                writers,
                readers,
                delivery.as_deref(),
                session.as_deref(),
            ),
            DriveCommand::Save { id, message } => drive::save(&id, message.as_deref()),
            DriveCommand::Restore { id } => drive::restore(&id),
            DriveCommand::Status { id } => drive::status(&id),
            DriveCommand::Clean { id } => drive::clean(id.as_deref()),
            DriveCommand::Caps { id, bytes, files } => drive::caps(&id, bytes, files),
            DriveCommand::Watch { session, quiet_ms } => watch::run(session.as_deref(), quiet_ms),
        },
        Command::Bench(command) => match command {
            BenchCommand::New {
                title,
                kind,
                problem,
                serves,
            } => bench::new(&title, kind.kind(), &problem, serves.as_deref()),
            BenchCommand::List { state } => bench::list(state.as_deref(), json),
            BenchCommand::Show { id } => bench::show(&id),
            BenchCommand::Drop { id, reason } => bench::drop(&id, &reason),
            BenchCommand::Feedback { id, text, changed } => {
                bench::feedback(&id, &text, changed.as_deref())
            }
            BenchCommand::Workshop { id, said, changed } => {
                bench::workshop(&id, said.as_deref(), changed.as_deref())
            }
            BenchCommand::Choose { id, option, delta } => {
                bench::choose(&id, option.as_deref(), &delta)
            }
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
                to,
            } => question::answer_from_record(&id, &text, &from_record, to.as_deref()),
            QuestionCommand::Contradict { id, text } => question::contradict(&id, &text),
            QuestionCommand::Decline { id, reason } => question::decline(&id, &reason),
        },
        Command::Rules(command) => match command {
            RulesCommand::Check => rules::check(),
        },
        Command::Events(command) => match command {
            EventsCommand::Query { target } => events::query(&target),
        },
        Command::Settings(command) => match command {
            cli::SettingsCommand::Show => settings::show(),
            cli::SettingsCommand::Set { key, value } => settings::set(&key, &value),
        },
        Command::Delivery(command) => match command {
            cli::DeliveryCommand::List { state } => delivery::list(state.as_deref(), json),
            cli::DeliveryCommand::Show { id } => delivery::show(&id),
            cli::DeliveryCommand::New {
                title,
                goal,
                initiative,
            } => delivery::new(&title, &goal, initiative.as_deref()),
            cli::DeliveryCommand::Plan { id } => delivery::plan(&id),
            cli::DeliveryCommand::Start { id } => delivery::start(&id),
            cli::DeliveryCommand::Review { id } => delivery::review(&id),
            cli::DeliveryCommand::Done { id } => delivery::done(&id),
            cli::DeliveryCommand::Abandon { id } => delivery::abandon(&id),
        },
        Command::Pitch(command) => match command {
            cli::PitchCommand::List { state } => pitch::list(state.as_deref(), json),
            cli::PitchCommand::Show { id } => pitch::show(&id),
            cli::PitchCommand::New {
                title,
                problem,
                ticket,
                research,
                initiative,
            } => pitch::new(&title, &problem, &ticket, &research, initiative.as_deref()),
            cli::PitchCommand::Explore { id } => pitch::explore(&id),
            cli::PitchCommand::Shape {
                id,
                appetite,
                solution,
                rabbit_holes,
                no_gos,
                delta,
            } => pitch::shape(
                &id,
                &minifactory_model::Shape {
                    appetite,
                    solution,
                    rabbit_holes: rabbit_holes.unwrap_or_default(),
                    no_gos: no_gos.unwrap_or_default(),
                    delta: delta.unwrap_or_default(),
                },
            ),
            cli::PitchCommand::Drop { id, reason } => pitch::drop(&id, &reason),
            cli::PitchCommand::Bet { id, into, size } => pitch::bet(&id, into.as_deref(), size),
        },
        Command::Initiative(command) => match command {
            cli::InitiativeCommand::List { state } => initiative::list(state.as_deref(), json),
            cli::InitiativeCommand::Show { id } => initiative::show(&id),
            cli::InitiativeCommand::New {
                title,
                why,
                measure,
                target,
                from,
                to,
            } => initiative::new(&title, &why, &measure, target, from.as_deref(), &to),
            cli::InitiativeCommand::Plan { id } => initiative::plan(&id),
            cli::InitiativeCommand::Start { id } => initiative::start(&id),
            cli::InitiativeCommand::Review { id } => initiative::review(&id),
            cli::InitiativeCommand::Achieve { id } => initiative::achieve(&id),
            cli::InitiativeCommand::Drop { id } => initiative::drop(&id),
            cli::InitiativeCommand::Measure { id, value } => initiative::measure(&id, value),
            cli::InitiativeCommand::Retarget { id, target } => initiative::retarget(&id, target),
        },
        Command::Report(args) => report::run(&args),
        Command::Ticket(command) => match command {
            TicketCommand::List(args) => notes::tickets(&args.notes(), json),
            TicketCommand::Show { id } => ticket::show(&id),
            TicketCommand::New(args) => note::write(&args.note()),
            TicketCommand::Accept { id } => ticket::accept(&id),
            TicketCommand::Wontdo { id, reason } => ticket::wontdo(&id, &reason),
            TicketCommand::Duplicate { id, of } => ticket::duplicate(&id, &of),
            TicketCommand::Refuse { id } => ticket::refuse(&id),
            TicketCommand::Recommend { id, advice } => ticket::recommend(&id, &advice),
        },
        Command::Note(command) => match command {
            NoteCommand::Write(args) => note::write(&args),
            NoteCommand::Obsolete { id, reason } => note::obsolete(&id, &reason),
            NoteCommand::MoveToProject { id } => note::move_to_project(&id),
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

/// The refusal of a command the triage agent may not run: the triage agent's writes are closed.
fn triage_refusal(command: &str) -> Failure {
    Failure::new(
        format!("cannot run minifactory {command} as agent:triage"),
        "the triage agent writes only draft deliveries and non-blocking questions at the project (DEC-0114)",
        Some(format!(
            "the human runs minifactory {command}, or the role that owns it does"
        )),
    )
    .refused()
}

/// The refusal of a note type given to `list` or `search --type`, which read the other
/// types: it names the command that does (DEC-0053, DEC-0067). Read from the parser's own context, not from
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
        "trap" | "traps" => "trap",
        "alert" | "alerts" => "alert",
        _ => return None,
    };
    Some(
        Failure::new(
            format!("cannot {command} {word}"),
            format!("{word} is a note type, which {command} does not read"),
            Some(match singular {
                "trap" => "minifactory architecture pitfalls".to_owned(),
                other => format!("minifactory ticket list --type {other}"),
            }),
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
