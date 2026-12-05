//! `minifactory decision`: propose a decision, and the human gates that settle it.

use crate::state::Store;
use anyhow::Result;
use minifactory_model::decision::{DecisionKind, Size, Template};
use minifactory_model::product::{Content, EntryId, ProductDraft};
use minifactory_model::{
    Decision, DecisionEvent, DecisionId, DecisionStatus, EntityKind, Snapshot,
};
use minifactory_store::Record;
use serde_json::json;

use crate::actor::{Actor, require_human};
use crate::cli::{DeltaArgs, TemplateArgs};
use crate::drive::role_of;
use crate::failure::Failure;
use crate::output::Output;
use crate::shown;
use crate::write::{Fault, retried, writer};

/// The output of a decision written by a command.
fn written(decision: &Decision) -> Output {
    Output::new(
        vec![format!(
            "decision {} {} {}",
            decision.id,
            decision.status.as_str(),
            decision.title
        )],
        json!({
            "id": decision.id.to_string(),
            "state": decision.status.as_str(),
            "title": decision.title,
        }),
    )
}

/// The template the options give, none when none is given, and the failure naming the
/// options still missing when only some are.
fn template(args: &TemplateArgs) -> Result<Option<Template>, Failure> {
    let what = "cannot propose a decision";
    let given = [
        args.kind.is_some(),
        args.decided.is_some(),
        args.gain.is_some(),
        args.risk.is_some(),
        args.size.is_some(),
        args.review_if.is_some(),
        args.origin.is_some(),
        args.size_means.is_some(),
    ];
    if !given.contains(&true) {
        return Ok(None);
    }
    let missing: Vec<&str> = [
        ("--kind", args.kind.is_some()),
        ("--decided", args.decided.is_some()),
        ("--gain", args.gain.is_some()),
        ("--risk", args.risk.is_some()),
        ("--size", args.size.is_some()),
        ("--review-if", args.review_if.is_some()),
        ("--from", args.origin.is_some()),
    ]
    .into_iter()
    .filter_map(|(name, present)| (!present).then_some(name))
    .collect();
    let fix = Some(
        "minifactory decision propose --title <t> --body <b> --kind <product|architecture|process> --decided <d> --gain <g> --risk <r> --size <XS|S|M|L|XL> --review-if <w> --from <f>"
            .to_owned(),
    );
    if !missing.is_empty() {
        return Err(Failure::new(
            what,
            format!(
                "a decision says what it gains, what it risks and how big it is: {} missing",
                missing.join(", ")
            ),
            fix,
        ));
    }
    let text = |value: &Option<String>| value.clone().unwrap_or_default();
    let kind: DecisionKind = text(&args.kind)
        .parse()
        .map_err(|err| Failure::new(what, err, fix.clone()))?;
    let size: Size = text(&args.size)
        .parse()
        .map_err(|err| Failure::new(what, err, fix.clone()))?;
    Ok(Some(Template {
        kind,
        decided: text(&args.decided),
        gain: text(&args.gain),
        risk: text(&args.risk),
        size,
        size_means: text(&args.size_means),
        review_if: text(&args.review_if),
        from: text(&args.origin),
    }))
}

/// The drafts the options give: adds, then changes, then ends.
fn delta(args: &DeltaArgs) -> Result<Vec<ProductDraft>, Failure> {
    let what = "cannot read the delta";
    let content = |json: &str| -> Result<Content, Failure> {
        serde_json::from_str(json).map_err(|err| {
            Failure::new(
                what,
                format!("{json}: {err}"),
                Some("the content is JSON such as {\"entry\":\"term\",\"id\":\"TRM-0001\",\"name\":\"Word\",\"meaning\":\"...\"}".to_owned()),
            )
        })
    };
    let entry = |text: &str| -> Result<EntryId, Failure> {
        text.parse().map_err(|err| Failure::new(what, err, None))
    };
    let version = |text: &str| -> Result<u32, Failure> {
        text.parse()
            .map_err(|_| Failure::new(what, format!("{text:?} is not a version number"), None))
    };
    let mut drafts = Vec::new();
    for json in &args.add {
        drafts.push(ProductDraft::Add {
            content: content(json)?,
            citations: Vec::new(),
        });
    }
    for chunk in args.change.chunks_exact(3) {
        if let [id, based_on, json] = chunk {
            drafts.push(ProductDraft::Change {
                id: entry(id)?,
                based_on: version(based_on)?,
                content: content(json)?,
                citations: Vec::new(),
            });
        }
    }
    for chunk in args.end.chunks_exact(2) {
        if let [id, based_on] = chunk {
            drafts.push(ProductDraft::End {
                id: entry(id)?,
                based_on: version(based_on)?,
            });
        }
    }
    Ok(drafts)
}

pub fn propose(
    title: &str,
    body: &str,
    template_args: &TemplateArgs,
    delta_args: &DeltaArgs,
) -> Result<Output> {
    let what = "cannot propose a decision";
    if title.trim().is_empty() {
        return Err(Failure::new(
            what,
            "its title is empty",
            Some("minifactory decision propose --title <title> --body <reasoning>".to_owned()),
        )
        .into());
    }
    // Checked before an identifier is allocated, as an empty title is: the model refuses it
    // when the decision is written, which would burn the number.
    if title.chars().any(char::is_control) {
        return Err(Failure::new(
            what,
            "its title holds a control character, such as a line break",
            Some("minifactory decision propose --title <one line> --body <reasoning>".to_owned()),
        )
        .into());
    }
    let template = template(template_args)?;
    let delta = delta(delta_args)?;
    if template.is_none() && !delta.is_empty() {
        return Err(Failure::new(
            what,
            "a delta needs the template: what it gains, what it risks and how big it is",
            Some(
                "add --kind, --decided, --gain, --risk, --size, --review-if and --from".to_owned(),
            ),
        )
        .into());
    }
    // Open to every role (DEC-0010): the agent's role under a marker, the human without.
    let actor = role_of(Actor::from_env()?);
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let decision = retried(what, "minifactory list decisions", || {
        let id = writer.allocate::<DecisionId>(actor)?;
        let mut decision = Decision::new(id, title).with_body(body);
        if let Some(template) = &template {
            decision = decision
                .with_template(template.clone())
                .with_delta(delta.clone());
        }
        writer.append::<Decision>(id, None, &Record::Created(decision.clone()), actor)?;
        Ok(decision)
    })?;
    let mut output = written(&decision);
    output.push_line(format!("next minifactory decision accept {}", decision.id));
    Ok(output)
}

/// A decision read for a command, or the failure that names why it cannot be.
fn read(store: &Store, id: DecisionId) -> Result<(crate::state::Head, Decision), Fault> {
    match store.read::<Decision>(id)? {
        Some(entry) => Ok((entry.head, entry.snapshot)),
        None => Err(shown::missing(&id, EntityKind::Decision).into()),
    }
}

/// A human gate on one decision: the event `make` builds from it is appended to its ref.
/// `store` is opened where the process is when it is `None`, after the gate and the id
/// are checked.
fn gate(
    store: Option<&Store>,
    actor: Actor,
    input: &str,
    command: &str,
    verb: &str,
    make: impl Fn(&Store, &Decision) -> Result<DecisionEvent, Fault>,
) -> Result<(Decision, DecisionEvent)> {
    require_human(actor, command)?;
    let id: DecisionId = shown::parse(input, EntityKind::Decision)?;
    let opened;
    let store = match store {
        Some(store) => store,
        None => {
            opened = crate::init::open()?;
            &opened
        }
    };
    let writer = writer(store)?;
    let what = format!("cannot {verb} {id}");
    let written = retried(&what, &format!("minifactory show {id}"), || {
        let (head, decision) = read(writer.store(), id)?;
        let event = make(writer.store(), &decision)?;
        decision.apply(&event)?;
        writer.append::<Decision>(
            id,
            Some(head),
            &Record::Event(event.clone()),
            role_of(actor),
        )?;
        // The server may have done more than the event says: accepting a decision whose
        // delta went stale sends it back to draft, so what is shown is what it holds.
        let (_, held) = read(writer.store(), id)?;
        Ok((held, event))
    })?;
    Ok(written)
}

pub fn accept(input: &str) -> Result<Output> {
    accepted(None, Actor::from_env()?, input)
}

/// [`accept`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn accept_in(store: &Store, actor: Actor, input: &str) -> Result<Output> {
    accepted(Some(store), actor, input)
}

fn accepted(store: Option<&Store>, actor: Actor, input: &str) -> Result<Output> {
    let (decision, _) = gate(
        store,
        actor,
        input,
        "decision accept",
        "accept",
        |_, decision| {
            Ok(DecisionEvent::Accepted {
                decision: decision.id,
            })
        },
    )?;
    if decision.status == DecisionStatus::Draft {
        return Err(Failure::new(
            format!("cannot accept {}", decision.id),
            decision
                .returned
                .as_deref()
                .unwrap_or("its delta is out of date"),
            Some(format!(
                "the decision is back in draft: minifactory decision redraft {} with the drafts on the current versions",
                decision.id
            )),
        )
        .into());
    }
    let mut output = written(&decision);
    // After the decision is recorded: a file that cannot be written is a warning, since
    // the acceptance stands and `minifactory agents` writes the file again.
    let opened;
    let store = match store {
        Some(store) => Some(store),
        None => match crate::init::open() {
            Ok(store) => {
                opened = store;
                Some(&opened)
            }
            Err(err) => {
                output.warn(format!(
                    "{}: run minifactory agents",
                    Failure::from_error(&err)
                ));
                None
            }
        },
    };
    if let Some(store) = store {
        match crate::agents::write_main(store) {
            Ok(Some(line)) => output.push_line(format!("note {line}")),
            // The base already holds the file as written: nothing to commit.
            Ok(None) => {}
            Err(failure) => output.warn(format!("{failure}; fix: minifactory agents")),
        }
    }
    Ok(output)
}

/// Rewrites the delta of a decision that went back to draft and proposes it again.
pub fn redraft(input: &str, delta_args: &DeltaArgs) -> Result<Output> {
    let delta = delta(delta_args)?;
    let actor = Actor::from_env()?;
    let id: DecisionId = shown::parse(input, EntityKind::Decision)?;
    let store = crate::init::open()?;
    let writer = writer(&store)?;
    let what = format!("cannot redraft {id}");
    let decision = retried(&what, &format!("minifactory show {id}"), || {
        let (head, decision) = read(writer.store(), id)?;
        let event = DecisionEvent::Redrafted {
            decision: id,
            delta: delta.clone(),
        };
        let after = decision.apply(&event)?;
        writer.append::<Decision>(id, Some(head), &Record::Event(event), role_of(actor))?;
        Ok(after)
    })?;
    Ok(written(&decision))
}

pub fn reject(input: &str) -> Result<Output> {
    rejected(None, Actor::from_env()?, input)
}

/// [`reject`] on an opened store, for `actor`: what `minifactory view` calls.
pub fn reject_in(store: &Store, actor: Actor, input: &str) -> Result<Output> {
    rejected(Some(store), actor, input)
}

fn rejected(store: Option<&Store>, actor: Actor, input: &str) -> Result<Output> {
    let (decision, _) = gate(
        store,
        actor,
        input,
        "decision reject",
        "reject",
        |_, decision| {
            Ok(DecisionEvent::Rejected {
                decision: decision.id,
            })
        },
    )?;
    Ok(written(&decision))
}

pub fn supersede(input: &str, by: &str) -> Result<Output> {
    let (decision, event) = gate(
        None,
        Actor::from_env()?,
        input,
        "decision supersede",
        "supersede",
        |store, decision| {
            let by: DecisionId = shown::parse(by, EntityKind::Decision)?;
            let (_, replacing) = read(store, by)?;
            Ok(decision.superseded_by(&replacing)?)
        },
    )?;
    let by = match event {
        DecisionEvent::Superseded { by, .. } => by.to_string(),
        DecisionEvent::Accepted { .. }
        | DecisionEvent::Rejected { .. }
        | DecisionEvent::Returned { .. }
        | DecisionEvent::Redrafted { .. } => String::new(),
    };
    let mut output = written(&decision);
    output.insert("by", json!(by));
    Ok(output)
}
