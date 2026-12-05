// What a CRDT costs to hold the factory's records: 500 entities whose status
// field changes 20 times each (10,000 writes), as one document.
use std::time::Instant;
const E: usize = 500;
const W: usize = 20;
const S: [&str; 5] = ["draft", "ready", "running", "review", "done"];

fn main() {
    // Loro
    // Re-do properly: one map per entity, then set fields.
    let doc = loro::LoroDoc::new();
    let root = doc.get_map("missions");
    let maps: Vec<loro::LoroMap> = (0..E).map(|e| root.insert_container(&format!("MIS-{e:04}"), loro::LoroMap::new()).unwrap()).collect();
    let t = Instant::now();
    for w in 0..W { for m in &maps { m.insert("status", S[w % 5]).unwrap(); m.insert("version", w as i64).unwrap(); } doc.commit(); }
    let el = t.elapsed();
    let snap = doc.export(loro::ExportMode::Snapshot).unwrap();
    let sh = doc.export(loro::ExportMode::shallow_snapshot(&doc.oplog_frontiers())).unwrap();
    let t2 = Instant::now(); let d2 = loro::LoroDoc::new(); d2.import(&snap).unwrap(); let load = t2.elapsed();
    println!("loro: {:.1} ms for {} writes, snapshot {} KB, shallow {} KB, load {:.1} ms", el.as_secs_f64()*1e3, E*W*2, snap.len()/1024, sh.len()/1024, load.as_secs_f64()*1e3);

    // Automerge
    use automerge::{transaction::Transactable, AutoCommit, ObjType, ROOT, ReadDoc};
    let mut doc = AutoCommit::new();
    let root = doc.put_object(ROOT, "missions", ObjType::Map).unwrap();
    let objs: Vec<_> = (0..E).map(|e| doc.put_object(&root, format!("MIS-{e:04}"), ObjType::Map).unwrap()).collect();
    let t = Instant::now();
    for w in 0..W { for o in &objs { doc.put(o, "status", S[w % 5]).unwrap(); doc.put(o, "version", w as i64).unwrap(); } doc.commit(); }
    let el = t.elapsed();
    let bytes = doc.save();
    let t2 = Instant::now(); let d2 = AutoCommit::load(&bytes).unwrap(); let load = t2.elapsed(); let _ = d2.length(ROOT);
    println!("automerge: {:.1} ms for {} writes, saved {} KB, load {:.1} ms", el.as_secs_f64()*1e3, E*W*2, bytes.len()/1024, load.as_secs_f64()*1e3);

    // Yrs
    use yrs::{Doc, Map, Transact, MapPrelim, ReadTxn, StateVector, updates::encoder::Encode};
    let doc = Doc::new();
    let root = doc.get_or_insert_map("missions");
    let maps: Vec<yrs::MapRef> = { let mut tx = doc.transact_mut(); (0..E).map(|e| root.insert(&mut tx, format!("MIS-{e:04}"), MapPrelim::default())).collect() };
    let t = Instant::now();
    for w in 0..W { let mut tx = doc.transact_mut(); for m in &maps { m.insert(&mut tx, "status", S[w % 5]); m.insert(&mut tx, "version", w as i64); } }
    let el = t.elapsed();
    let upd = doc.transact().encode_state_as_update_v1(&StateVector::default());
    let upd2 = doc.transact().encode_state_as_update_v2(&StateVector::default());
    println!("yrs: {:.1} ms for {} writes, update v1 {} KB, v2 {} KB", el.as_secs_f64()*1e3, E*W*2, upd.len()/1024, upd2.len()/1024);

    // Plain rows: what the server keeps (current row per entity) and what it ships per change.
    let row = r#"{"id":"MIS-0042","status":"running","version":12}"#;
    println!("plain snapshot: {} KB for {E} rows; one delta ~{} B", E*row.len()/1024, 120);
}
