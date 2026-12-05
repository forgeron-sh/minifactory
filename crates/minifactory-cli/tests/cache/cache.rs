//! The tests of the cache (MIS-0163, milestone 1).

#[path = "../support/mod.rs"]
mod support;

use std::net::TcpStream;
use std::time::Duration;

use minifactory_cli::client::{Applied, Cache, Cached, Client};
use minifactory_model::stored::Record;
use minifactory_model::{Decision, DecisionEvent, DecisionId, EntityId, HumanForm, Role};
use minifactory_protocol::{
    Append, ClientMessage, Command, Entity, Event, Refusal, ServerMessage, SyncGroup, TokenKind,
    Versioned,
};
use support::Served;
use tungstenite::client::IntoClientRequest;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

const HUMAN: Role = Role::Human(HumanForm::Terminal);
const SLUG: &str = "demo";

fn decision_id(number: u32) -> DecisionId {
    format!("DEC-{number:04}").parse().unwrap()
}

fn proposed(number: u32) -> Versioned {
    Versioned {
        sequence: 1,
        entity: Entity::Decision(Decision::new(decision_id(number), "A decision")),
    }
}

fn delta(sync_id: u64, entities: Vec<Versioned>) -> ServerMessage {
    ServerMessage::Delta(minifactory_protocol::Delta {
        sync_id,
        mutation: None,
        entities,
    })
}

fn bootstrapped(entities: Vec<Versioned>, sync_id: u64) -> Cache {
    let mut cache = Cache::in_memory().unwrap();
    cache.bootstrap(&[SyncGroup::Project]).unwrap();
    cache
        .apply(ServerMessage::Snapshot { sync_id, entities })
        .unwrap();
    cache
}

fn accept(number: u32, sequence: u64) -> Command {
    Command::Append(Append {
        actor: HUMAN,
        id: EntityId::Decision(decision_id(number)),
        sequence,
        event: Event::Decision(DecisionEvent::Accepted {
            decision: decision_id(number),
        }),
    })
}

fn state_of(cache: &Cache, number: u32) -> Cached {
    cache
        .read(EntityId::Decision(decision_id(number)))
        .unwrap()
        .unwrap()
}

#[test]
fn deltas_apply_in_sync_id_order_and_one_applied_twice_changes_nothing() {
    let mut cache = bootstrapped(vec![], 0);
    for (sync_id, number) in [(1, 1), (2, 2)] {
        let applied = cache.apply(delta(sync_id, vec![proposed(number)])).unwrap();
        assert_eq!(
            applied,
            Applied::Updated {
                sync_id,
                settled: None
            }
        );
    }
    assert_eq!(cache.sync_id().unwrap(), Some(2));
    // Sent again, and an older one behind it.
    cache.apply(delta(2, vec![proposed(2)])).unwrap();
    cache.apply(delta(1, vec![proposed(1)])).unwrap();
    assert_eq!(cache.sync_id().unwrap(), Some(2));
    assert_eq!(cache.entities().unwrap().len(), 2);
}

#[test]
fn a_delta_with_a_gap_applies_nothing_and_asks_for_a_bootstrap_from_the_last_sync_id() {
    let mut cache = bootstrapped(vec![proposed(1)], 1);
    let applied = cache.apply(delta(3, vec![proposed(3)])).unwrap();
    assert_eq!(
        applied,
        Applied::Gap(Box::new(ClientMessage::Bootstrap {
            sync_id: Some(1),
            groups: vec![SyncGroup::Project]
        }))
    );
    assert_eq!(cache.sync_id().unwrap(), Some(1));
    assert_eq!(cache.entities().unwrap().len(), 1);
}

#[test]
fn a_cache_survives_being_closed_and_reopened() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo.sqlite");
    {
        let mut cache = Cache::open(&path).unwrap();
        cache.bootstrap(&[SyncGroup::Project]).unwrap();
        cache
            .apply(ServerMessage::Snapshot {
                sync_id: 4,
                entities: vec![proposed(1)],
            })
            .unwrap();
        cache.mutate("m1", accept(1, 1)).unwrap();
    }
    let cache = Cache::open(&path).unwrap();
    assert_eq!(cache.sync_id().unwrap(), Some(4));
    assert_eq!(cache.groups().unwrap(), vec![SyncGroup::Project]);
    assert_eq!(cache.pending().unwrap().len(), 1);
    assert!(state_of(&cache, 1).pending);
}

#[test]
fn a_pending_write_shows_through_the_model_and_its_delta_confirms_it() {
    let mut cache = bootstrapped(vec![proposed(1)], 1);
    cache.mutate("m1", accept(1, 1)).unwrap();
    let shown = state_of(&cache, 1);
    assert!(shown.pending);
    assert_eq!(shown.versioned.sequence, 2);
    let Entity::Decision(decision) = &shown.versioned.entity else {
        unreachable!("a decision");
    };
    assert_ne!(decision, &Decision::new(decision_id(1), "A decision"));

    // The server's answer: the same entity, confirmed.
    let confirmed = Versioned {
        sequence: 2,
        entity: shown.versioned.entity.clone(),
    };
    let applied = cache
        .apply(ServerMessage::Delta(minifactory_protocol::Delta {
            sync_id: 2,
            mutation: Some("m1".to_owned()),
            entities: vec![confirmed],
        }))
        .unwrap();
    assert_eq!(
        applied,
        Applied::Updated {
            sync_id: 2,
            settled: Some("m1".to_owned())
        }
    );
    assert!(cache.pending().unwrap().is_empty());
    assert!(!state_of(&cache, 1).pending);
}

#[test]
fn a_refusal_undoes_the_pending_write() {
    let mut cache = bootstrapped(vec![proposed(1)], 1);
    cache.mutate("m1", accept(1, 1)).unwrap();
    let refusal = Refusal::not_found("gone");
    let applied = cache
        .apply(ServerMessage::Refused {
            mutation: Some("m1".to_owned()),
            refusal: refusal.clone(),
        })
        .unwrap();
    assert_eq!(
        applied,
        Applied::Refused {
            mutation: Some("m1".to_owned()),
            refusal
        }
    );
    assert!(cache.pending().unwrap().is_empty());
    let shown = state_of(&cache, 1);
    assert!(!shown.pending);
    assert_eq!(shown.versioned, proposed(1));
}

#[test]
fn pending_writes_replay_on_top_of_what_a_delta_brings_and_queue_in_order() {
    let mut cache = bootstrapped(vec![proposed(1)], 1);
    cache.mutate("m1", accept(1, 1)).unwrap();
    cache.mutate("m2", accept(2, 1)).unwrap();
    // Another actor's delta brings DEC-0002 under the pending write on it.
    cache.apply(delta(2, vec![proposed(2)])).unwrap();
    assert!(state_of(&cache, 1).pending);
    assert!(state_of(&cache, 2).pending);
    let order: Vec<String> = cache
        .pending()
        .unwrap()
        .into_iter()
        .map(|pending| pending.mutation)
        .collect();
    assert_eq!(order, ["m1", "m2"]);

    // A write queued twice under one id stays one.
    cache.mutate("m1", accept(1, 1)).unwrap();
    assert_eq!(cache.pending().unwrap().len(), 2);

    // The same sequence moved under a pending write: it has no local effect, and stays
    // queued for the server to refuse.
    let moved = Versioned {
        sequence: 5,
        entity: proposed(1).entity,
    };
    cache.apply(delta(3, vec![moved])).unwrap();
    assert!(!state_of(&cache, 1).pending);
    assert_eq!(cache.pending().unwrap().len(), 2);
}

struct Socket(WebSocket<MaybeTlsStream<TcpStream>>);

impl Socket {
    fn connect(served: &Served, token: &str) -> Self {
        let url = served.url.replace("http://", "ws://");
        let mut request = format!("{url}/p/{SLUG}/sync")
            .into_client_request()
            .unwrap();
        request
            .headers_mut()
            .insert("authorization", format!("Bearer {token}").parse().unwrap());
        let (socket, _) = tungstenite::connect(request).unwrap();
        match socket.get_ref() {
            MaybeTlsStream::Plain(stream) => stream
                .set_read_timeout(Some(Duration::from_secs(10)))
                .unwrap(),
            _ => unreachable!("plain"),
        }
        Self(socket)
    }

    fn send(&mut self, message: &ClientMessage) {
        self.0
            .send(Message::text(serde_json::to_string(message).unwrap()))
            .unwrap();
    }

    fn receive(&mut self) -> ServerMessage {
        loop {
            if let Message::Text(text) = self.0.read().unwrap() {
                return serde_json::from_str(text.as_str()).unwrap();
            }
        }
    }
}

fn decisions(client: &Client, count: usize) {
    for _ in 0..count {
        let id = client.allocate::<DecisionId>().unwrap();
        client
            .append::<Decision>(
                id,
                None,
                &Record::Created(Decision::new(id, "Served")),
                HUMAN,
            )
            .unwrap();
    }
}

/// Every entity of a cache as `(id, sequence, snapshot)`, sorted.
fn contents(cache: &Cache) -> Vec<(String, u64, Entity)> {
    let mut all: Vec<_> = cache
        .entities()
        .unwrap()
        .into_iter()
        .map(|cached| {
            (
                cached.versioned.entity.id().to_string(),
                cached.versioned.sequence,
                cached.versioned.entity,
            )
        })
        .collect();
    all.sort_by(|a, b| a.0.cmp(&b.0));
    all
}

#[test]
fn a_gap_against_the_real_server_is_cured_by_a_bootstrap_and_the_cache_equals_the_servers() {
    let served = Served::start(SLUG);
    let token = served.token(TokenKind::Human, SLUG);
    let client = served.client(SLUG, &token);

    let mut socket = Socket::connect(&served, &token);
    let mut cache = Cache::in_memory().unwrap();
    socket.send(&cache.bootstrap(&[SyncGroup::Project]).unwrap());
    let first = socket.receive();
    assert!(matches!(first, ServerMessage::Snapshot { .. }));
    cache.apply(first).unwrap();

    // Four decisions, each an allocation and a creation: eight `syncId`s, of which the
    // cache never sees the ones between the first and the last.
    decisions(&client, 4);
    let mut deltas: Vec<ServerMessage> = (0..8).map(|_| socket.receive()).collect();
    let four = deltas.pop().unwrap();
    let one = deltas.remove(0);
    assert!(matches!(
        cache.apply(one).unwrap(),
        Applied::Updated { sync_id: 1, .. }
    ));
    let Applied::Gap(bootstrap) = cache.apply(four).unwrap() else {
        unreachable!("a gap");
    };
    assert_eq!(cache.sync_id().unwrap(), Some(1));

    socket.send(&bootstrap);
    let since = socket.receive();
    assert!(
        matches!(since, ServerMessage::Since { sync_id: 8, .. }),
        "{since:?}"
    );
    cache.apply(since).unwrap();
    assert_eq!(cache.sync_id().unwrap(), Some(8));

    // A second cache, bootstrapped from nothing, is the server's state.
    let mut fresh_socket = Socket::connect(&served, &token);
    let mut fresh = Cache::in_memory().unwrap();
    fresh_socket.send(&fresh.bootstrap(&[SyncGroup::Project]).unwrap());
    fresh.apply(fresh_socket.receive()).unwrap();
    assert_eq!(contents(&cache).len(), 4);
    assert_eq!(contents(&cache), contents(&fresh));
}

#[test]
fn a_mutation_sent_over_the_socket_is_confirmed_and_one_the_server_refuses_is_undone() {
    let served = Served::start(SLUG);
    let token = served.token(TokenKind::Human, SLUG);
    let client = served.client(SLUG, &token);
    decisions(&client, 1);

    let mut socket = Socket::connect(&served, &token);
    let mut cache = Cache::in_memory().unwrap();
    socket.send(&cache.bootstrap(&[SyncGroup::Project]).unwrap());
    cache.apply(socket.receive()).unwrap();

    socket.send(&cache.mutate("m1", accept(1, 1)).unwrap());
    assert!(state_of(&cache, 1).pending);
    let applied = cache.apply(socket.receive()).unwrap();
    assert!(matches!(
        applied,
        Applied::Updated {
            settled: Some(_),
            ..
        }
    ));
    assert!(!state_of(&cache, 1).pending);

    // Written again at the old sequence: the entity moved, so the server refuses.
    socket.send(&cache.mutate("m2", accept(1, 1)).unwrap());
    let applied = cache.apply(socket.receive()).unwrap();
    assert!(matches!(
        applied,
        Applied::Refused {
            mutation: Some(_),
            ..
        }
    ));
    assert!(cache.pending().unwrap().is_empty());
}

#[test]
fn groups_are_held_when_their_snapshot_applies_and_a_changed_set_asks_for_everything() {
    let mut cache = bootstrapped(vec![proposed(1)], 3);
    let mission = SyncGroup::Mission {
        mission: "MIS-0001".parse().unwrap(),
    };
    let both = [SyncGroup::Project, mission];

    // Widened: everything is asked, and a cut before the answer asks for everything again.
    let message = cache.bootstrap(&both).unwrap();
    assert!(matches!(
        message,
        ClientMessage::Bootstrap { sync_id: None, .. }
    ));
    let message = cache.bootstrap(&both).unwrap();
    assert!(matches!(
        message,
        ClientMessage::Bootstrap { sync_id: None, .. }
    ));
    cache
        .apply(ServerMessage::Snapshot {
            sync_id: 5,
            entities: vec![proposed(1)],
        })
        .unwrap();
    let message = cache.bootstrap(&both).unwrap();
    assert!(matches!(
        message,
        ClientMessage::Bootstrap {
            sync_id: Some(5),
            ..
        }
    ));

    // Narrowed: the dropped group's entities must go, so everything is asked.
    let message = cache.bootstrap(&[SyncGroup::Project]).unwrap();
    assert!(matches!(
        message,
        ClientMessage::Bootstrap { sync_id: None, .. }
    ));
}

#[test]
fn a_write_queued_again_under_one_id_sends_the_command_first_stored() {
    let cache = bootstrapped(vec![proposed(1), proposed(2)], 1);
    cache.mutate("m1", accept(1, 1)).unwrap();
    let again = cache.mutate("m1", accept(2, 1)).unwrap();
    assert_eq!(
        again,
        ClientMessage::Mutate {
            mutation: "m1".to_owned(),
            command: accept(1, 1)
        }
    );
}
