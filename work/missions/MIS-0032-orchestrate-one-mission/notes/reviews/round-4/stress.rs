
#[test]
#[ignore]
fn review4_stress() {
    for signal in ["INT", "TERM", "HUP"] {
        for _ in 0..15 {
            let fx = Fx::new();
            let before = fx.base_tip();
            let run = in_a_group(&fx, &[("AGENT_SIGNAL_ROLE", "coder"), ("AGENT_SIGNAL", signal)]);
            let launched = fx.launched();
            let (killed, runs) = fx.ticks();
            let mut why = Vec::new();
            if run.code != 1 { why.push(format!("code {}", run.code)); }
            let stop = run.stdout.lines().chain(run.stderr.lines()).any(|l| l.contains("stopped") && l.contains("interrupted") && l.contains("minifactory orchestrate MIS-0001"));
            if !stop { why.push("no interrupted stop".into()); }
            if run.stdout.contains("merged") { why.push("merged".into()); }
            if fx.base_tip() != before { why.push("base moved".into()); }
            if !(["coder", "reviewer"].starts_with(&launched.iter().map(String::as_str).collect::<Vec<_>>()) && !launched.is_empty()) { why.push(format!("launched {launched:?}")); }
            if launched == ["coder"] && fx.mission().state != MissionState::Review { why.push("state".into()); }
            let late: Vec<i64> = runs.iter().map(|r| *r as i64 - killed as i64).collect();
            if runs.iter().any(|r| *r > killed) { why.push("run after kill".into()); }
            eprintln!("R4 {signal} {} launched {:?} run_minus_kill_ticks {:?} :: {}", if why.is_empty() { "OK".to_string() } else { format!("FAIL[{}]", why.join("; ")) }, launched, late, run.stdout.replace('\n', " | "));
        }
    }
}
