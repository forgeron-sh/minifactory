use minifactory_model::*;
use minifactory_store::{Record, Store};
use std::time::{SystemTime, UNIX_EPOCH};
fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let store = Store::open(std::path::Path::new(&a[1])).unwrap();
    match a[2].as_str() {
        "mission" => {
            let id = store.allocate::<MissionId>().unwrap();
            store.append::<MissionSnapshot>(id, None, &Record::Created(Mission::new(id, "M"))).unwrap();
            println!("{id}");
        }
        "session" => {
            let mission: MissionId = a[3].parse().unwrap();
            let role: Role = a[4].parse().unwrap();
            let id = store.allocate::<SessionId>().unwrap();
            let s = Session::start(id, mission, role, "h", Timestamp::from_unix_seconds(now()), 300).unwrap();
            store.append::<Session>(id, None, &Record::Created(s)).unwrap();
            println!("{id}");
        }
        "end" => {
            let id: SessionId = a[3].parse().unwrap();
            let e = store.read::<Session>(id).unwrap().unwrap();
            store.append::<Session>(id, Some(e.head), &Record::Event(SessionEvent::Ended{at: Timestamp::from_unix_seconds(now()), how: Ending::Exited{code:0}})).unwrap();
        }
        _ => panic!(),
    }
}
