//! `minifactory sync`: fetch from the authority, then push to it, and say what moved and
//! what did not.

use anyhow::Result;
use minifactory_model::{
    DecisionId, DriveId, EntityId, FixId, MilestoneId, MissionId, NumberedId, Question, Role,
};
use minifactory_store::layout::{self, Named};
use minifactory_store::{Fetched, Flagged, Pushed, Stray, Synced};
use crate::state::{Store};
use serde_json::{Value, json};

use crate::actor::Actor;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown::{plural, stray_reason};

/// The fix for an authority that cannot be used.
const SET_AUTHORITY: &str = "git remote add <name> <url>, then minifactory init --authority <name>";

/// `output` of a human gate with the line that says the authority has not seen it, and
/// `"sent": false`, when an authority is set. A gate writes locally and sends nothing:
/// nothing gives gates a push, so the human is told what sends it. Without an authority,
/// or for a failed output, `output` is returned as it is.
pub fn unsent(output: Output) -> Output {
    match crate::init::open() {
        Ok(store) => unsent_in(output, &store),
        Err(_) => output,
    }
}

/// [`unsent`] on an opened store: what `minifactory view` calls, which runs in the store it
/// shows and not in the working directory of the process.
pub fn unsent_in(output: Output, store: &Store) -> Output {
    if output.failure().is_some() {
        return output;
    }
    let Some(authority) = store.authority() else {
        return output;
    };
    let Ok(mut json) = serde_json::from_str::<Value>(&output.json_line()) else {
        return output;
    };
    let mut lines: Vec<String> = output.text().lines().map(str::to_owned).collect();
    lines.push(format!("unsent {authority}"));
    lines.push("next minifactory sync".to_owned());
    let mut human: Vec<String> = output
        .render(crate::form::Form::Human)
        .lines()
        .map(str::to_owned)
        .collect();
    human.push(crate::ui::note(&format!("not sent to {authority}")));
    human.push(crate::ui::next("minifactory sync"));
    if let Value::Object(map) = &mut json {
        map.insert("sent".to_owned(), json!(false));
    }
    let mut next = Output::new(lines, json).with_human(human);
    for warning in output.warnings() {
        next.warn(warning.clone());
    }
    match output.code() {
        Some(code) => next.with_code(code),
        None => next,
    }
}

/// The configured authority, checked to be a remote's name: the store names its tracking
/// refs after it, so a URL or a path would fail every fetch while pushes went through.
pub fn authority(store: &Store) -> Result<String, Failure> {
    let Some(authority) = store.authority() else {
        return Err(Failure::new(
            "cannot sync",
            "no authority is configured, so nothing was fetched or pushed",
            Some("minifactory init --authority <remote>".to_owned()),
        ));
    };
    let remotes = store.remotes();
    if remotes.contains(&authority) {
        return Ok(authority);
    }
    Err(Failure::new(
        format!("cannot sync with {authority:?}"),
        format!(
            "the authority must be a configured remote name, not a URL or a path, since the \
             store names its tracking refs after it (remotes here: {})",
            if remotes.is_empty() {
                "none".to_owned()
            } else {
                remotes.join(", ")
            }
        ),
        Some(SET_AUTHORITY.to_owned()),
    ))
}

/// The local refs under a type's folder that the store skips. Readers skip them, but a
/// push carries them to the authority and a write can still trip on them.
fn junk(store: &Store) -> Result<Vec<Stray>, Failure> {
    fn of<I: NumberedId>(store: &Store, junk: &mut Vec<Stray>) -> Result<(), Failure> {
        let listing = store
            .list::<I>()
            .map_err(|err| Failure::store(format!("cannot list {}", plural(I::KIND)), &err))?;
        junk.extend(listing.strays);
        Ok(())
    }
    let mut junk = Vec::new();
    of::<MissionId>(store, &mut junk)?;
    of::<MilestoneId>(store, &mut junk)?;
    of::<FixId>(store, &mut junk)?;
    of::<DecisionId>(store, &mut junk)?;
    of::<DriveId>(store, &mut junk)?;
    Ok(junk)
}

fn flagged_json(flagged: &[Flagged]) -> Vec<Value> {
    flagged
        .iter()
        .map(|flag| json!({ "reference": flag.reference, "reason": flag.reason }))
        .collect()
}

fn strays_json(strays: &[Stray]) -> Vec<Value> {
    strays
        .iter()
        .map(|stray| json!({ "reference": stray.reference, "reason": stray_reason(stray.reason) }))
        .collect()
}

/// The identifier at the end of a ref, for the command that shows it.
fn id_of(reference: &str) -> &str {
    reference.rsplit('/').next().unwrap_or(reference)
}

/// The two answers of a question whose ref diverged: the one given here and the one on
/// the authority, `None` for a question not answered yet.
struct Answers {
    reference: String,
    here: Option<String>,
    authority: Option<String>,
}

/// The answers of each diverged ref that names a question. A question whose snapshot
/// cannot be read on either side is left out, and its line stays as it is.
fn answers(store: &Store, authority: &str, diverged: &[String]) -> Vec<Answers> {
    diverged
        .iter()
        .filter_map(|reference| match layout::named(reference) {
            Some(Named::Entity(EntityId::Question(id))) => {
                let here = store.read::<Question>(id).ok()??;
                let there = store.read_tracked::<Question>(authority, id).ok()??;
                Some(Answers {
                    reference: reference.clone(),
                    here: here.snapshot.answer.map(|answer| answer.text),
                    authority: there.snapshot.answer.map(|answer| answer.text),
                })
            }
            // Only a question is answered; every other ref keeps the same line.
            Some(Named::Entity(_) | Named::Counter(_) | Named::Content(_)) | None => None,
        })
        .collect()
}

/// An answer as one line: quoted, so a line break in it is escaped.
fn quoted(answer: Option<&String>) -> String {
    answer.map_or_else(|| "not answered".to_owned(), |text| format!("{text:?}"))
}

/// The lines for the refs a fetch flagged, in the order `sync` prints them: tampered, then
/// boards, then content that cannot be restored. `init` prints the same lines.
pub fn flag_lines(fetched: &Fetched) -> Vec<String> {
    let mut text = Vec::new();
    text.extend(fetched.tampered.iter().map(|flag| {
        format!(
            "tampered {} {}; minifactory log {} shows its history",
            flag.reference,
            flag.reason,
            id_of(&flag.reference)
        )
    }));
    // A mission whose creation group another clone is still writing reads this way too,
    // so this is a state to wait on before it is a fault (NB-0024).
    text.extend(fetched.boards.iter().map(|flag| {
        format!(
            "board {} does not read back yet: {}; a creation still being written by another clone reads this way, so sync again, and if it stays, minifactory show {}",
            id_of(&flag.reference),
            flag.reason,
            id_of(&flag.reference)
        )
    }));
    text.extend(fetched.contents.iter().map(|flag| {
        format!(
            "content {} cannot be restored: {}; it is kept as fetched, and minifactory list drives reports it",
            flag.reference, flag.reason
        )
    }));
    text
}

/// The JSON keys `tampered`, `boards` and `contents` of a fetch, as `sync` gives them.
pub fn flags_json(fetched: &Fetched) -> [(&'static str, Value); 3] {
    [
        ("tampered", Value::Array(flagged_json(&fetched.tampered))),
        ("boards", Value::Array(flagged_json(&fetched.boards))),
        ("contents", Value::Array(flagged_json(&fetched.contents))),
    ]
}

fn report(authority: &str, synced: &Synced, junk: &[Stray], answers: &[Answers]) -> Output {
    let fetched = &synced.fetched;
    let mut text = Vec::new();
    text.extend(
        fetched
            .forwarded
            .iter()
            .map(|reference| format!("fetched {reference}")),
    );
    text.extend(fetched.diverged.iter().map(|reference| {
        let line = format!(
            "diverged {reference}: written here and on {authority} since the last sync; left as it is"
        );
        match answers.iter().find(|answers| answers.reference == *reference) {
            Some(answers) => format!(
                "{line}; answered here: {}; on {authority}: {}",
                quoted(answers.here.as_ref()),
                quoted(answers.authority.as_ref())
            ),
            None => line,
        }
    }));
    text.extend(
        fetched
            .refused
            .iter()
            .map(|stray| format!("refused {} {}", stray.reference, stray_reason(stray.reason))),
    );
    text.extend(flag_lines(fetched));
    text.extend(fetched.dropped.iter().map(|reference| {
        format!("dropped {reference} its drive was cleaned, so its content is deleted here too")
    }));
    text.extend(junk.iter().map(|stray| {
        format!(
            "junk {} {}; a push carries it to {authority}, remove it with git update-ref -d {}",
            stray.reference,
            stray_reason(stray.reason),
            stray.reference
        )
    }));
    let pushed = match &synced.pushed {
        Pushed::Sent => {
            text.push(format!("pushed {authority}"));
            true
        }
        Pushed::Refused { .. } => {
            text.push(format!("unpushed {authority}"));
            false
        }
    };
    let human = text.iter().map(|line| human_line(line)).collect();
    let output = Output::new(
        text,
        json!({
            "authority": authority,
            "forwarded": fetched.forwarded,
            "diverged": fetched.diverged,
            "refused": strays_json(&fetched.refused),
            "tampered": flagged_json(&fetched.tampered),
            "boards": flagged_json(&fetched.boards),
            "contents": flagged_json(&fetched.contents),
            "dropped": fetched.dropped,
            "junk": strays_json(junk),
            "answers": answers
                .iter()
                .map(|answers| json!({
                    "reference": answers.reference,
                    "here": answers.here,
                    "authority": answers.authority,
                }))
                .collect::<Vec<_>>(),
            "pushed": pushed,
        }),
    );
    let output = output.with_human(human);
    match &synced.pushed {
        Pushed::Sent => output,
        Pushed::Refused { reason } => output.failed(refused(authority, &fetched.diverged, reason)),
    }
}

/// The human form of one line of the report: what moved is `✓`, what needs a look `!`,
/// what was left as it was dim, a refused push `✗`.
pub fn human_line(line: &str) -> String {
    use crate::ui::{Tone, note, ok, paint};
    match line.split_once(' ') {
        Some(("fetched", reference)) => ok(&format!("fetched {reference}")),
        Some(("pushed", authority)) => ok(&format!("pushed to {authority}")),
        Some(("unpushed", authority)) => {
            paint(Tone::Danger, &format!("✗ nothing pushed to {authority}"))
        }
        Some(("dropped", rest)) => note(&format!("dropped {rest}")),
        Some((
            keyword @ ("diverged" | "refused" | "tampered" | "board" | "content" | "junk"),
            rest,
        )) => paint(Tone::Warning, &format!("! {keyword} {rest}")),
        Some(_) | None => line.to_owned(),
    }
}

/// Why the push was refused. A diverged ref refuses every push of this clone until the
/// work on it is redone on the authority's head, so it is named (NB-0027).
fn refused(authority: &str, diverged: &[String], reason: &str) -> Failure {
    let what = format!("cannot push to {authority}");
    let tracking = |reference: &str| {
        reference.replacen(
            minifactory_store::layout::ROOT,
            &format!("refs/remotes/{authority}/minifactory/"),
            1,
        )
    };
    // A counter has no events to look at, and `log` takes an entity: it is named only
    // for an entity, and a counter gets its update-ref alone (NB-0028).
    let entity = diverged
        .iter()
        .find_map(|reference| match layout::named(reference) {
            Some(Named::Entity(id)) => Some((reference, id)),
            Some(Named::Counter(_) | Named::Content(_)) | None => None,
        });
    let counter = diverged
        .iter()
        .find(|reference| matches!(layout::named(reference), Some(Named::Counter(_))));
    let content = diverged
        .iter()
        .find(|reference| matches!(layout::named(reference), Some(Named::Content(_))));
    // A log holds one file and has no events to look at, so it gets its update-ref
    // alone (NB-0206).
    let log = diverged
        .iter()
        .find_map(|reference| layout::log_session(reference).map(|id| (reference, id)));
    let mut fixes = Vec::new();
    if let Some((reference, id)) = log {
        fixes.push(format!(
            "git update-ref {reference} {} takes the authority's log of {id} and drops the one written here",
            tracking(reference)
        ));
    }
    if let Some((reference, id)) = entity {
        fixes.push(format!(
            "minifactory log {id} shows the events written here; git update-ref {reference} {} takes the authority's head and drops them",
            tracking(reference)
        ));
    }
    if let Some(reference) = counter {
        fixes.push(format!(
            "git update-ref {reference} {} takes the authority's counter",
            tracking(reference)
        ));
    }
    // A drive has one writer at a time and nothing is merged (DEC-0004): the saves made
    // here are dropped, after the folder's files are kept aside.
    if let Some(reference) = content {
        fixes.push(format!(
            "git update-ref {reference} {} takes the authority's content and drops the saves made here, then minifactory drive restore",
            tracking(reference)
        ));
    }
    match diverged.first() {
        Some(first) => {
            if fixes.is_empty() {
                fixes.push(format!(
                    "git update-ref {first} {} takes the authority's head",
                    tracking(first)
                ));
            }
            Failure::new(
                what,
                format!(
                    "{} diverged: written here and on the authority since the last sync, so the push is refused as a whole and nothing moved",
                    diverged.join(", ")
                ),
                Some(fixes.join("; ")),
            )
        }
        None => Failure::new(
            what,
            format!("the authority refused it and nothing moved: {reason}"),
            Some("minifactory sync again".to_owned()),
        ),
    }
}

/// Refuses the roles whose records are sent when their session ends (DEC-0053). Read
/// before the store is opened, so nothing is fetched or pushed.
fn require_not_a_builder(actor: Actor) -> Result<(), Failure> {
    match actor {
        Actor::Agent(Role::Coder | Role::Fixer) => Err(Failure::new(
            format!("cannot run minifactory sync as {actor}"),
            "this role's records are sent when its session ends (DEC-0053)",
            Some("the human runs minifactory sync".to_owned()),
        )
        .refused()),
        Actor::Human
        | Actor::Agent(Role::Author | Role::Reviewer | Role::Steward | Role::Human(_)) => Ok(()),
    }
}

pub fn run() -> Result<Output> {
    require_not_a_builder(Actor::from_env()?)?;
    let store = crate::init::open()?;
    let authority = authority(&store)?;
    let junk = junk(&store)?;
    let synced = store
        .exchange(&authority)
        .map_err(|err| Failure::store(format!("cannot sync with {authority}"), &err))?;
    let answers = answers(&store, &authority, &synced.fetched.diverged);
    Ok(report(&authority, &synced, &junk, &answers))
}
