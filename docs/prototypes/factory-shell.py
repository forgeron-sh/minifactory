#!/usr/bin/env python3
"""Prototype of the factory's next shape, on fake data: view-shell.py plus the product side.

view-shell.py is the accepted reference for the view (DEC-0060 to DEC-0062) and is left as
it is. This copy adds what no decision settles yet, to discuss before any is written:

  Hierarchy     Initiative (strategy) > Pitch (proposal) > Delivery (deliverable) >
                Mission (execution) > Ticket (unit of work)
  Product       identity, glossary, features: what the product is now, in the store,
                edited through deltas that missions carry
  Initiatives   the result aimed at over a period: a measure, a target, where it stands
  Shaping       idea, exploring, shaped, then a human bet that hands the pitch to a delivery;
                a pitch holds the problem, the appetite, the solution, research, sketches
  Sketches      where an idea is thought through before the code: prototypes, mockups,
                drawings; a human chooses a variant
  Architecture  components, conventions (where each comes from, what enforces it), pitfalls
                tied to paths, libraries and tools with their radar ring, third parties,
                under an architecture check
  Decisions     the trace of a choice that matters, in plain words: what we gain, what we
                risk, its size; its delta drafts the entries it writes in the Product and the
                Architecture, applied when it is accepted; only a decision authorizes a bet
  Research      what was learnt outside the code: sources, when it was last checked, what
                it feeds (pitches, benches, sketches, decisions); a watch is kept current
  Bench         a pipeline for a rational decision: a problem goes in, research, options and
                tries come out, a workshop loops with the human until they are satisfied, then
                a recommendation and a human choice
  Tickets       work to do: bugs, incidents, risks, debt, tasks, requests; triage and
                backlog by hand, then planned, in progress and done follow the mission
                that closes the ticket
  Deliveries    a goal and its missions (DEC-0048's initiative, renamed), born from a bet,
                from the steward gathering tickets, or from the human; activating it is the bet
  Human         the human gate before the merge, when the project or the mission asks for
                one: an outcome review, or a plain validation
  Outcome       what a mission shows it did, pinned to a commit
  Releases      a version gathers deliveries and missions; bump and notes from the deltas
  Health        the signals (rates with their sample and percentile basis, measures),
                the mailbox of signals and agents' reports, the inspections, and the
                improvements they propose
  Cost          the month, a merged mission, the spend a day, and where the money goes:
                by model, by operation, each delivery against its appetite
  Checks        the coder is done: minifactory opens a pull request with its text, GitHub
                Actions runs the jobs (side by side, after what they need, or skipped by
                their condition); a failure goes back to the coder, a pass calls the
                reviewer, and a valid review merges the pull request
  Questions     a ticket: a session lacked what it needed. Routed to an agent first, then to
                the human; closing one says where the answer goes (a decision, a term, a
                convention, a pitfall, a ticket, or local), so the next session knows
  Gates         the factory's Settings name who acts at each gate: human, veto after a
                delay, or auto; Settings also hold the agents and the flow, and Preferences
                one person's display
  Context       what a session was given at its start: injected, on disk, on demand

Run:   python3 factory-shell.py          Nerd Font icons (the terminal needs a Nerd Font)
       python3 factory-shell.py --plain    Unicode only      --ascii   ASCII only

Keys
  1-9, 0     Home, Inbox, Initiatives, Tickets, Product, Shaping, Missions, Health, Cost; 0 Settings
             (the other pages from the sidebar)
  <          move between the sidebar and the content
  ↑↓ / j k   move          ←→  columns
  tab ⇧tab   saved views, the sections of Product, Architecture and Health, the tabs of a ticket
  ⏎          open          esc  close / back
  t          list / board  a    answer a question (in a ticket)
  v h u x l  acts of view; b f c on pitches, releases and outcomes, r on a failed check run:
             only shown, never run
  ?          help          q    quit

Nothing here touches a repository.
"""

import curses
import locale
import math
import os
import sys
import textwrap
import time

ASCII = "--ascii" in sys.argv
# Nerd Font icons by default (the terminal font has them); --plain keeps to Unicode.
NERD = not ASCII and "--plain" not in sys.argv

G = {
    "draft": "◌", "ready": "○", "running": "◍", "checks": "◐", "review": "◉", "done": "●", "held": "‖",
    "problem": "✕", "needs": "◆", "check": "✓", "fail": "✗", "wait": "◆", "dot": "·",
    "on": "▮", "off": "▯", "box": "☐", "boxed": "☑", "decision": "◇", "file": "▤",
    "model": "◎", "drive": "▣", "dir_open": "▾", "dir_shut": "▸", "home": "⌂", "session": "▸", "note": "✎", "arrow": "›",
    "tl": "╭", "tr": "╮", "bl": "╰", "br": "╯", "h": "─", "v": "│", "lt": "├", "rt": "┤",
    "idea": "✧", "exploring": "◔", "shaped": "◑", "bet": "◆", "dropped": "✕",
    "planned": "○", "frozen": "◇", "candidate": "◉", "released": "●",
    "proposed": "◌", "building": "◍", "live": "●", "deprecated": "◐", "removed": "✕",
    "map": "▦", "pitch": "✧", "release": "⬡", "signal": "≈", "warn": "▲",
    "outcome": "⊙", "human": "◈", "sketch": "◫", "settled": "●", "active": "◍", "in review": "◉", "archived": "○",
    "trial": "◑", "adopted": "●", "dismissed": "✕",
}
if ASCII:
    G.update({
        "draft": ".", "ready": "o", "running": "~", "checks": "%", "review": "@", "done": "*", "held": "|",
        "problem": "x", "needs": "!", "check": "v", "fail": "x", "wait": "w", "dot": "-",
        "on": "#", "off": ".", "box": "[ ]", "boxed": "[x]", "decision": "<>", "file": "#",
        "model": "@", "drive": "D", "dir_open": "v", "dir_shut": ">", "home": "^", "session": ">", "note": "n", "arrow": ">",
        "tl": "+", "tr": "+", "bl": "+", "br": "+", "h": "-", "v": "|", "lt": "+", "rt": "+",
        "idea": "?", "exploring": "~", "shaped": "o", "bet": "!", "dropped": "x",
        "planned": "o", "frozen": "=", "candidate": "@", "released": "*",
        "proposed": ".", "building": "~", "live": "*", "deprecated": "-", "removed": "x",
        "map": "M", "pitch": "?", "release": "R", "signal": "s", "warn": "!",
        "outcome": "O", "human": "H", "sketch": "K", "settled": "*", "active": "~", "in review": "@", "archived": "o",
        "trial": "~", "adopted": "*", "dismissed": "x",
    })

if NERD:
    # Font Awesome 4 and Octicons glyphs as Nerd Fonts patch them; Powerline caps for pills.
    G.update({
        "home": "\uf015", "needs": "\uf06a", "session": "\uf120", "drive": "\uf0a0",
        "decision": "\uf0e3", "note": "\uf02d", "model": "\uf0e7",
        "file": "\uf016", "dir_open": "\uf07c", "dir_shut": "\uf07b", "wait": "\uf059",
        "held": "\uf04c", "check": "\uf00c", "fail": "\uf00d", "branch": "\ue0a0",
        "merge": "\uf419", "commit": "\uf417", "host": "\uf108", "clock": "\uf017",
        "user": "\uf007", "cap_l": "\ue0b6", "cap_r": "\ue0b4", "bolt": "\uf0e7",
    })
else:
    G.update({"branch": "", "merge": "⎇" if not ASCII else "Y", "commit": G["dot"], "host": G["home"], "clock": G["wait"],
              "user": G["session"], "cap_l": "", "cap_r": "", "bolt": G["dot"]})

SPINNER = "⠋⠙⠹⠸⠼⠴⠦⠧⠇⠏"

GEO5 = {  # the home banner's face: geometric, five rows, drawn two cells per pixel
    "M": ["#   #", "## ##", "# # #", "#   #", "#   #"], "I": ["#", "#", "#", "#", "#"],
    "N": ["#   #", "##  #", "# # #", "#  ##", "#   #"], "F": ["####", "#   ", "### ", "#   ", "#   "],
    "A": [" ## ", "#  #", "####", "#  #", "#  #"], "C": [" ###", "#   ", "#   ", "#   ", " ###"],
    "T": ["#####", "  #  ", "  #  ", "  #  ", "  #  "], "O": [" ## ", "#  #", "#  #", "#  #", " ## "],
    "R": ["### ", "#  #", "### ", "# # ", "#  #"], "Y": ["#   #", " # # ", "  #  ", "  #  ", "  #  "],
}


def geo_banner(word="MINIFACTORY"):
    rows = []
    for r in range(5):
        rows.append("  ".join("".join("██" if c == "#" else "  " for c in GEO5[ch][r]) for ch in word))
    return rows


BANNER = {  # half blocks, three rows
    "M": ["█▀▄▀█", "█ ▀ █", "▀   ▀"], "I": ["█", "█", "▀"], "N": ["█▄  █", "█ ▀▄█", "▀   ▀"],
    "F": ["█▀▀▀", "█▀▀ ", "▀   "], "A": ["▄▀▀▄", "█▀▀█", "▀  ▀"], "C": ["▄▀▀▀", "█   ", " ▀▀▀"],
    "T": ["▀█▀", " █ ", " ▀ "], "O": ["▄▀▀▄", "█  █", " ▀▀ "], "R": ["█▀▀▄", "█▀▀▄", "▀  ▀"],
    "Y": ["█   █", " ▀▄▀ ", "  ▀  "],
}

# ---------------------------------------------------------------- fake data
NOW = time.time()
PROJECT, BRANCH = "greet", "master"
PROJECTS = ["greet", "wc-lite", "minifactory"]  # what `view --all` lists, from projects.toml

LOGS = {
    "coder": ["Reading mission MIS-{n} and its decisions", "minifactory milestone start MIL-{n}",
              "Writing tests first: tests/greet.rs", "cargo test: 3 failed (expected)",
              "Implementing greet in src/lib.rs", "cargo test: 6 passed", "git commit -m 'greet'",
              "minifactory milestone done MIL-{n}"],
    "reviewer": ["Checks passed at the head, mission check included: reviewing",
                 "Context pack: diff main..HEAD, 2 files, 3 callers, rules from master",
                 "Finder contract: checklist line 1 tested by greets_by_name, report matches the diff",
                 "Finder defects, run 1 of 2: 1 finding", "Finder defects, run 2 of 2: the same finding",
                 "Verifier: refuted, an empty name is rejected upstream in parse_args",
                 "No block, no chore, no ticket: writing review.md", "minifactory review valid"],
    "fix": ["Reading FIX-0004: run #213 failed, test (stable), log attached",
            "minifactory fix start FIX-0004", "lone_cr_is_a_line_end: 'a\\rb' gives 1 line, wants 2",
            "Ending a line on a lone CR in src/lib.rs", "cargo +stable test: 17 passed",
            "cargo +1.80 test: 17 passed", "git commit -m 'Count a lone CR as a line end'",
            "minifactory fix done FIX-0004"],
    "merge": ["Merging master d83065c into minifactory/MIS-0008",
              "CONFLICT (content): Merge conflict in src/lib.rs",
              "Both sides cannot stand: asking the human", "minifactory question ask: greet returns Yo or Greetings?",
              "Answer QST-0002: Keep Greetings", "Resolved src/lib.rs to the MIS-0008 side",
              "cargo test: 6 passed", "minifactory checks: test passed", "minifactory fix done FIX-0003"],
}


def ses(sid, mission, role, state, dur="", how="", start=None, log="coder"):
    n = mission[-2:]
    return {"id": sid, "mission": mission, "role": role, "state": state, "dur": dur, "how": how,
            "start": start, "log": [line.format(n=n) for line in LOGS[log]], "model": "sonnet",
            "host": "cloud"}


SESSIONS = [
    ses("SES-0027", "MIS-0003", "coder", "running", start=NOW - 18, log="fix"),
    ses("SES-0024", "MIS-0008", "coder", "running", start=NOW - 42, log="merge"),
    ses("SES-0026", "MIS-0010", "coder", "ended", "1m14s", "exited 0: fix round 1 pushed"),
    ses("SES-0023", "MIS-0008", "coder", "waiting", "21s", "waiting on QST-0002", log="merge"),
    ses("SES-0022", "MIS-0008", "reviewer", "ended", "25s", "exited 0", log="reviewer"),
    ses("SES-0020", "MIS-0008", "coder", "ended", "1m02s", "exited 0"),
    ses("SES-0025", "MIS-0010", "coder", "ended", "3m48s", "exited 0"),
    ses("SES-0021", "MIS-0007", "reviewer", "ended", "31s", "exited 0", log="reviewer"),
    ses("SES-0019", "MIS-0007", "coder", "ended", "58s", "exited 0"),
    ses("SES-0018", "MIS-0007", "coder", "failed", "30m00s", "timed out after 1800s"),
    ses("SES-0006", "MIS-0003", "reviewer", "ended", "40s", "exited 0", log="reviewer"),
    ses("SES-0005", "MIS-0003", "coder", "ended", "2m10s", "exited 0"),
]

# The project's GitHub workflow is the gate: minifactory opens a pull request when the coder
# is done, GitHub Actions runs the jobs on the merged result (refs/pull/N/merge), a failure
# goes back to the coder, a pass calls the reviewer, and a valid review merges the pull request.
CI_YML = [
    "# .github/workflows/ci.yml",
    "on: pull_request",
    "jobs:",
    "  fmt:",
    "    runs-on: ubuntu-latest",
    "    steps: [checkout, run: cargo fmt --check]",
    "  mission:",
    "    runs-on: ubuntu-latest",
    "    steps: [checkout, run: minifactory check mission]",
    "  clippy:",
    "    runs-on: ubuntu-latest",
    "    steps: [checkout, rust-cache, run: cargo clippy --all-targets -- -D warnings]",
    "  build:",
    "    runs-on: ubuntu-latest",
    "    steps: [checkout, rust-cache, run: cargo build --locked]",
    "  deny:",
    "    if: needs.changes.outputs.lockfile == 'true'",
    "    steps: [checkout, run: cargo deny check]",
    "  test:",
    "    needs: build",
    "    strategy:",
    "      matrix: {toolchain: [stable, '1.80']}",
    "    steps: [checkout, rust-cache, run: cargo +${{ matrix.toolchain }} test --locked]",
    "  doc:",
    "    needs: build",
    "    steps: [checkout, rust-cache, run: cargo doc --no-deps]",
    "  bench:",
    "    needs: test",
    "    if: contains(github.event.pull_request.labels.*.name, 'perf')",
    "    steps: [checkout, run: hyperfine ...]",
    "  outcome:",
    "    needs: test",
    "    if: contains(github.event.pull_request.labels.*.name, 'outcome-review')",
    "    steps: [checkout, run: minifactory outcome record]",
]
CHECK_CMD = {"fmt": "cargo fmt --check", "clippy": "cargo clippy --all-targets -- -D warnings",
             "build": "cargo build --locked", "deny": "cargo deny check", "test": "cargo +{m} test --locked",
             "doc": "cargo doc --no-deps", "bench": "hyperfine --export-json bench.json ...",
             "outcome": "minifactory outcome record", "mission": "minifactory check mission"}
CHECK_NEEDS = {"test": ["build"], "doc": ["build"], "bench": ["test"], "outcome": ["test"]}
CHECK_IF = {"deny": "Cargo.lock changed", "bench": "the pull request is labelled perf",
            "outcome": "the pull request is labelled outcome-review"}
CHECK_STYLE = {"passed": "green", "failed": "red", "running": "yellow", "queued": "dim", "skipped": "faint",
               "cancelled": "faint", "stale": "orange"}
CHECK_LOG = {
    "fmt": ["Checking formatting of 4 files", "ok"],
    "mission": ["2 files changed, both inside the touches", "tests before code: 3 milestones out of 3",
                "no test removed or ignored", "no dependency added"],
    "clippy": ["Checking greet v0.3.0", "Finished `dev` profile in 38.2s", "0 warnings"],
    "build": ["Restored cache key v1-rust-ubuntu-9f2c (hit)", "Compiling greet v0.3.0",
              "Finished `dev` profile [unoptimized + debuginfo] in 41s"],
    "test": ["Finished `test` profile in 4.1s", "Running unittests src/lib.rs", "running 14 tests",
             "test greet::tests::greets_world ... ok", "test count::tests::words_ascii ... ok",
             "test count::tests::words_unicode ... ok", "test count::tests::crlf_one_line_end ... ok",
             "test result: ok. 14 passed; 0 failed"],
    "doc": ["Documenting greet v0.3.0", "Finished in 16.8s", "Generated target/doc/greet/index.html"],
    "bench": ["Benchmark 1: target/release/greet World", "Time (mean ± σ): 1.2 ms ± 0.1 ms",
              "against master: 1.03 ± 0.05 times faster"],
}
CHECK_FAIL_LOG = {
    "test": ["Finished `test` profile in 4.0s", "Running tests/crlf.rs", "running 3 tests",
             "test crlf_one_line_end ... ok", "test crlf_mixed_with_lf ... ok",
             "test lone_cr_is_a_line_end ... FAILED", "",
             "---- lone_cr_is_a_line_end stdout ----",
             "thread 'lone_cr_is_a_line_end' panicked at tests/crlf.rs:31:5:",
             "assertion `left == right` failed", "  left: 1", " right: 2",
             "test result: FAILED. 2 passed; 1 failed"],
    "clippy": ["Checking greet v0.3.0", "error: this `if` has identical blocks",
               "  --> src/count.rs:44:9", "   = note: `-D clippy::if-same-then-else` implied by `-D warnings`",
               "error: could not compile `greet` (lib) due to 1 previous error"],
}


def check_jobs(states, durs, why=None):
    """The jobs of one run, in the order of the workflow; test runs once per toolchain."""
    jobs = []
    for name, label, matrix in [("fmt", "fmt", None), ("mission", "mission", None), ("clippy", "clippy", None), ("build", "build", None),
                                ("deny", "deny", None), ("test", "test (stable)", "stable"),
                                ("test", "test (1.80)", "1.80"), ("doc", "doc", None), ("bench", "bench", None),
                                ("outcome", "outcome", None)]:
        st = states.get(label, "passed")
        log = CHECK_LOG.get(name, [])
        if st == "failed":
            log = CHECK_FAIL_LOG[name]
        elif st in ("skipped", "cancelled", "queued"):
            log = []
        jobs.append({"name": name, "label": label, "state": st, "dur": durs.get(label, ""),
                     "needs": CHECK_NEEDS.get(name, []), "if": CHECK_IF.get(name),
                     "cmd": CHECK_CMD[name].format(m=matrix), "log": log, "why": (why or {}).get(label, "")})
    return jobs


SKIPS = {"deny": "skipped: Cargo.lock did not change", "bench": "skipped: the pull request is not labelled perf",
         "outcome": "skipped: the pull request is not labelled outcome-review"}
DONE = {"fmt": "12s", "mission": "3s", "clippy": "48s", "build": "52s", "test (stable)": "21s", "test (1.80)": "24s", "doc": "19s"}
SKIPPED = {"deny": "skipped", "bench": "skipped", "outcome": "skipped"}
CHECK_RUNS = [
    {"id": "#214", "mission": "MIS-0010", "pr": 61, "state": "running", "start": NOW - 31, "dur": "",
     "head": "9ab31f0", "base": "master d83065c", "push": "coder SES-0026, fix round 1",
     "then": "the reviewer starts when it passes",
     "jobs": check_jobs({**SKIPPED, "test (stable)": "running", "test (1.80)": "running", "doc": "running",
                         "outcome": "skipped"},
                        {"fmt": "11s", "mission": "3s", "clippy": "47s", "build": "55s"}, SKIPS)},
    {"id": "#213", "mission": "MIS-0003", "pr": 59, "state": "failed", "dur": "1m38s",
     "head": "e5a8f12", "base": "master d83065c", "push": "coder SES-0005",
     "then": "sent back to the coder: FIX-0004, SES-0027 resumed",
     "jobs": check_jobs({**SKIPPED, "test (stable)": "failed", "test (1.80)": "failed"}, DONE,
                        {**SKIPS, "bench": "skipped: test failed and bench needs it"}),
     "sent": {"fix": "FIX-0004", "to": "coder SES-0027, resumed", "job": "test (stable)",
              "line": "tests/crlf.rs:31: lone_cr_is_a_line_end: left 1, right 2"}},
    {"id": "#212", "mission": "MIS-0010", "pr": 61, "state": "failed", "dur": "1m21s",
     "head": "71bc0aa", "base": "master d83065c", "push": "coder SES-0025",
     "then": "sent back to the coder: FIX-0005, fixed in 9ab31f0",
     "jobs": check_jobs({**SKIPPED, "clippy": "failed"}, {**DONE, "clippy": "39s"}, SKIPS),
     "sent": {"fix": "FIX-0005", "to": "coder SES-0026, resumed", "job": "clippy",
              "line": "src/count.rs:44: this `if` has identical blocks"}},
    {"id": "#211", "mission": "MIS-0007", "pr": 58, "state": "passed", "dur": "1m44s",
     "head": "3e4f5a6", "base": "master 69b9751", "push": "coder SES-0019",
     "then": "reviewer SES-0021 valid, pull request merged as a1b2c3d",
     "jobs": check_jobs({**SKIPPED, "bench": "passed"}, {**DONE, "bench": "18s"},
                        {**SKIPS, "bench": ""})},
    {"id": "#209", "mission": "MIS-0008", "pr": 60, "state": "cancelled", "dur": "-",
     "head": "b7c8d9e", "base": "master d83065c", "push": "coder SES-0020",
     "then": "the pull request conflicts with master: back to the coder (DEC-0042)",
     "jobs": check_jobs({label: "cancelled" for label in ["fmt", "mission", "clippy", "build", "deny", "test (stable)",
                                                          "test (1.80)", "doc", "bench", "outcome"]}, {},
                        {label: "GitHub builds no merge ref for a pull request that conflicts"
                         for label in ["fmt", "mission", "clippy", "build", "deny", "test (stable)", "test (1.80)", "doc",
                                       "bench", "outcome"]})},
]
# The pull request minifactory opens for a mission: the title and body it writes from the
# mission and the coder's report, and where the pull request stands.
PULLS = {
    "MIS-0015": {"number": 63, "state": "open", "title": "MIS-0015 Print usage on --help",
                 "labels": ["minifactory"], "review": "valid; the human gate is a validation",
                 "body": ["Print one usage line and the list of flags on --help, and exit 0.",
                          "", "Product: + FEAT-0010.", "Checks passed (run #215). Review valid (SES-0029).",
                          "Waits for a human validation before the merge: the project's gate policy asks one for "
                          "every change to src/main.rs."]},
    "MIS-0013": {"number": 62, "state": "open", "title": "MIS-0013 Print counts as an aligned table",
                 "labels": ["minifactory", "outcome-review"], "review": "valid; the human gate is an outcome review",
                 "body": ["When several files are given, print one row per file and a total row, columns aligned.",
                          "", "Product: + FEAT-0009.", "Checks passed, outcome recorded at 2d4e6f8. Review valid.",
                          "Waits for an outcome review: compare the frames with the chosen variant of SKT-0001."]},
    "MIS-0010": {"number": 61, "state": "open", "title": "MIS-0010 Count words in Unicode text",
                 "labels": ["minifactory"], "review": "waits for the checks",
                 "body": ["Count words by Unicode word boundaries, so that accented and non-Latin text is counted "
                          "like ASCII.", "",
                          "Milestones: MIL-0011 Unicode word boundaries, MIL-0013 Tests.",
                          "Closes DEF-0001. Product: ~ FEAT-0004.",
                          "Report: words split on UAX #29 boundaries; 6 new tests on French, Greek and Japanese text.",
                          "Fix round 1: clippy found identical branches in src/count.rs (run #212)."]},
    "MIS-0003": {"number": 59, "state": "open", "title": "MIS-0003 Fix CRLF input",
                 "labels": ["minifactory"], "review": "not yet: checks failed",
                 "body": ["Count CRLF as one line end in src/lib.rs, so that a file written on Windows gives the "
                          "same counts.", "", "Closes DEF-0002, ALR-0001. Product: ~ FEAT-0003.",
                          "Fix round 1 in progress: run #213 failed on lone_cr_is_a_line_end."]},
    "MIS-0008": {"number": 60, "state": "open", "title": "MIS-0008 Greet with Greetings",
                 "labels": ["minifactory"], "review": "not yet: the pull request conflicts",
                 "body": ['Change greet in src/lib.rs to return "Greetings, <name>!".', "",
                          "Product: ~ FEAT-0001.", "Merge round 1: master changed greet in MIS-0007; QST-0002 asked which."]},
    "MIS-0007": {"number": 58, "state": "merged", "title": "MIS-0007 Greet with Yo",
                 "labels": ["minifactory"], "review": "valid, by reviewer SES-0021",
                 "body": ["Make greet return \"Yo, <name>!\".", "", "Merged by minifactory as a1b2c3d (squash), "
                          "on the reviewer's valid verdict."]},
}


def checks_of(mid):
    return [r for r in CHECK_RUNS if r["mission"] == mid]


MISSIONS = [
    {"id": "MIS-0011", "title": "Parse command-line flags", "state": "draft", "diff": "medium", "age": "4m", "needs": "to validate",
     "body": "Accept -l, -w and -c to print only the line, word or character count, in that order when several are given.",
     "milestones": [("MIL-0014", False, "Flag parser"), ("MIL-0015", False, "Help text")],
     "touches": ["src/main.rs", "src/args.rs"]},
    {"id": "MIS-0009", "title": "Shout: upper-case greeting", "state": "ready", "diff": "low", "age": "12m", "note": "queued 1st",
     "body": "Add pub fn shout(name: &str) -> String returning the greeting in upper case, with unit tests.",
     "milestones": [("MIL-0012", False, "shout()")], "touches": ["src/lib.rs"]},
    {"id": "MIS-0012", "title": "Wrap long lines at 80 columns", "state": "ready", "diff": "high", "age": "9m", "note": "queued 2nd", "model": "opus",
     "body": "Add an option --wrap N that wraps output lines at N columns, 80 by default.",
     "milestones": [("MIL-0016", False, "Wrapper"), ("MIL-0017", False, "CLI option")],
     "touches": ["src/lib.rs", "src/main.rs"]},
    {"id": "MIS-0008", "title": "Greet with Greetings", "state": "running", "diff": "low", "age": "6m", "round": "merge round 1", "needs": "QST-0002",
     "body": 'Change greet in src/lib.rs to return "Greetings, <name>!" instead of "Welcome, <name>!", and update its tests.',
     "milestones": [("MIL-0008", True, "greet")],
     "fixes": [("FIX-0003", False, "Merge master into minifactory/MIS-0008")],
     "touches": ["src/lib.rs"]},
    {"id": "MIS-0003", "title": "Fix CRLF input", "state": "running", "round": "fix round 1",
     "fixes": [("FIX-0004", False, "Count a lone CR as a line end")],
     "diff": "low", "age": "1h",
     "body": "Count CRLF as one line end in src/lib.rs, so that a file written on Windows gives the same counts.",
     "milestones": [("MIL-0005", True, "CRLF counted as one line end")], "touches": ["src/lib.rs"]},
    {"id": "MIS-0015", "title": "Print usage on --help", "state": "human", "diff": "low", "age": "2m", "needs": "validation", "gate": "validation",
     "body": "Print one usage line and the list of flags on --help, and exit 0.",
     "milestones": [("MIL-0020", True, "Usage text")], "touches": ["src/main.rs"]},
    {"id": "MIS-0013", "title": "Print counts as an aligned table", "state": "human", "diff": "low", "age": "7m", "needs": "outcome review", "gate": "outcome review",
     "body": "When several files are given, print one row per file and a total row, columns aligned on the widest count.",
     "milestones": [("MIL-0018", True, "Table layout"), ("MIL-0019", True, "Total row")],
     "touches": ["src/main.rs"], "sketches": ["SKT-0001"],
     "outcome": {"sentence": "Counts of several files read as one aligned table, at 80 columns and in a 40-column pane.",
                 "why": "the mission asks for it: outcome_review = \"visual\"",
                 "evidence": [
                     ("frame", "80 columns, three files", "9c4e1aa", True,
                      ["$ wc-lite a.txt notes.txt long-name.md", "  lines   words   chars  file",
                       "     42     318    1904  a.txt", "      7      51     260  notes.txt",
                       "   1203    9876   61022  long-name.md", "   1252   10245   63186  total"]),
                     ("frame", "40 columns, same files", "9c4e1aa", True,
                      ["  lines  words  chars file", "     42    318   1904 a.txt",
                       "      7     51    260 notes.txt", "   1203   9876  61022 long-nam…",
                       "   1252  10245  63186 total"]),
                     ("benchmark", "1 000 files of 1 kB, median of 5 runs", "9c4e1aa", True,
                      ["before (6856def)   41 ms", "after  (9c4e1aa)   43 ms   +5%, within the 10% budget"]),
                     ("frame", "80 columns, first try", "4b0d3f2", False,
                      ["  42 318 1904 a.txt", "  7 51 260 notes.txt"]),
                 ]}},
    {"id": "MIS-0010", "title": "Count words in Unicode text", "state": "checks", "round": "fix round 1",
     "diff": "medium", "age": "3m",
     "body": "Count words by Unicode word boundaries, so that accented and non-Latin text is counted like ASCII.",
     "milestones": [("MIL-0011", True, "Unicode word boundaries"), ("MIL-0013", True, "Tests")],
     "touches": ["src/lib.rs"]},
]
for i, t, hsh, age in [("MIS-0007", "Greet with Yo", "a1b2c3d", "8m"),
                       ("MIS-0006", "Greet with Howdy", "69b9751", "1h"),
                       ("MIS-0005", "Greet with Hey", "d83065c", "1h"),
                       ("MIS-0004", "Greet with Welcome", "6856def", "2h"),
                       ("MIS-0002", "Farewell", "db4207c", "2h"),
                       ("MIS-0001", "Greet", "dccba3c", "2h")]:
    MISSIONS.append({"id": i, "title": t, "state": "done", "diff": "low", "age": age,
                     "hash": hsh, "body": f"Merged into {BRANCH} at {hsh}.", "milestones": [("MIL-x", True, t)],
                     "touches": ["src/lib.rs"]})
MISSIONS.append({"id": "MIS-0014", "title": "Read input in 64 kB chunks", "state": "draft", "diff": "medium", "age": "5m", "needs": "to validate",
                 "body": "Read files and stdin in 64 kB chunks, so a 2 GB file takes under 16 MB; a CRLF split "
                         "across two chunks is one line end.",
                 "milestones": [("MIL-0020", False, "Chunked reader"), ("MIL-0021", False, "Split CRLF")],
                 "touches": ["src/lib.rs"], "closes": ["RSK-0001", "DBT-0003"]})
# a mission declares the tickets its merge closes, as `Fixes #12`
for _mid, _tids in {"MIS-0003": ["DEF-0002", "ALR-0001"], "MIS-0010": ["DEF-0001"], "MIS-0004": ["DBT-0001"]}.items():
    next(m for m in MISSIONS if m["id"] == _mid)["closes"] = _tids

QUESTIONS = {"QST-0002": ("MIS-0008", "greet returns Yo or Greetings?",
                          "MIS-0007 (on master) made greet return 'Yo'; MIS-0008 makes it return 'Greetings'. "
                          "One function cannot return both. I recommend 'Yo': it is already merged.")}
# A question goes first to the agent that can answer from the record (the author for a
# mission, product for a pitch); only what it cannot answer reaches the human. Closing a
# question says what the answer becomes, so an answer is never lost in a closed question.
QUESTION_STYLE = {"open": "accent", "answered": "green", "assumed": "yellow"}
QUESTION_LIST = [
    {"id": "QST-0003", "mission": "MIS-0012", "title": "Wrap at the terminal width when it is known?", "state": "open",
     "asked_by": "coder", "session": "SES-0017", "age": "9m", "answer": None, "blocking": False,
     "route": [("author", "could not answer: PIT-0002 says 80 and nothing about the terminal"), ("human", "waiting")],
     "assume": "wrap at 80 whatever the terminal, as the pitch says; the terminal width is a later mission",
     "body": "The pitch says 80 by default. A terminal that reports 120 columns would then wrap too early."},
    {"id": "QST-0002", "mission": "MIS-0008", "title": "greet returns Yo or Greetings?", "state": "open",
     "asked_by": "coder", "session": "SES-0023", "age": "3m", "answer": None,
     "route": [("author", "could not answer: two merged missions disagree"), ("human", "waiting")],
     "body": QUESTIONS["QST-0002"][2]},
    {"id": "QST-0004", "mission": "MIS-0010", "title": "Is a tab a word separator?", "state": "answered",
     "asked_by": "coder", "session": "SES-0025", "age": "20m", "answer": "Yes: TRM-0002 counts runs between word boundaries",
     "route": [("author", "answered from TRM-0002")], "became": ("local", "applied in MIS-0010"),
     "body": "A tab between two words: separator, or part of a word?"},
    {"id": "QST-0005", "mission": "MIS-0003", "title": "Is a lone CR a line end?", "state": "answered",
     "asked_by": "coder", "session": "SES-0005", "age": "1h", "answer": "Yes, as old Mac files end lines with CR",
     "route": [("author", "could not answer: no term of the glossary says"), ("human", "answered")],
     "became": ("pitfall", "TRP-0001"), "body": "CRLF is one line end. What about a CR alone?"},
    {"id": "QST-0006", "mission": "MIS-0011", "title": "Should --help be translated?", "state": "assumed",
     "asked_by": "author", "session": "SES-0029", "age": "3h", "answer": None, "blocking": False,
     "route": [("product", "could not answer"), ("human", "no answer in 2h")],
     "assume": "English only, as every other output", "became": ("assumed", "applied in MIS-0011"),
     "body": "The help text is the first thing a user reads."},
    {"id": "QST-0001", "mission": "MIS-0006", "title": "greet returns Hey or Howdy?", "state": "answered",
     "asked_by": "coder", "session": "SES-0015", "age": "2h", "answer": "Keep Howdy",
     "route": [("author", "could not answer"), ("human", "answered")], "became": ("local", "applied in MIS-0006"),
     "body": "MIS-0005 (on master) made greet return 'Hey'; MIS-0006 makes it return 'Howdy'. "
             "One function cannot return both. I recommend 'Hey': it is already merged."},
]
# A decision is the trace of a choice that matters: what it says, in plain words, what we gain,
# what we risk and how big it is. It carries a delta, drafts of the entries it writes in the
# Product and the Architecture, applied when it is accepted. Not every change is a decision;
# the moves that must be traced are, and some need one: only a decision authorizes a bet.
DECISION_KINDS = {"product": "violet", "architecture": "accent", "process": "yellow"}
DECISIONS = [
    {"id": "DEC-0006", "title": "Bet on counting from standard input", "state": "proposed", "kind": "product",
     "body": "Bet on PIT-0003: with no file named, wc-lite reads standard input, as GNU wc does.",
     "gain": "Scripts can pipe into wc-lite; REQ-0001 is answered and INI-0001 moves.",
     "risk": "A script that pipes nothing could hang; SKT-0002 variant C refuses a terminal to avoid it.",
     "size": ("S", "1 mission"), "from": "PIT-0003", "authorizes": ["bet on PIT-0003"],
     "delta": [("+", "Product", "Features", "FEAT-0009", "Count a stream", "proposed"),
               ("~", "Product", "Features", "FEAT-0003", "Count lines: a stream too", "")],
     "review_if": "a script hangs on wc-lite with no input"},
    {"id": "DEC-0008", "title": "Plan: counting is fast on large files", "state": "proposed", "kind": "product",
     "body": "Plan INI-0004 for 2027 Q2: count 1 GB no slower than GNU wc.",
     "gain": "CI jobs that count large logs stop waiting on wc-lite.",
     "risk": "Speed work may fight DEC-0001 (std only); RES-0003 is stale and must be measured again first.",
     "size": ("L", "a delivery of 3 to 5 missions"), "from": "INI-0004", "authorizes": ["plan INI-0004"],
     "delta": [], "review_if": "RES-0003, measured again, shows no gap"},
    {"id": "DEC-0007", "title": "Plan: machine-readable output for scripts", "state": "accepted", "kind": "product",
     "body": "Plan INI-0005 for 2027 Q2: ten scripts of the corpus parse --json.",
     "gain": "Scripts stop breaking when the spacing changes.", "risk": "Field names become a public contract.",
     "size": ("M", "1 pitch, 2 missions"), "from": "INI-0005", "authorizes": ["plan INI-0005", "plan DLV-0005"], "delta": [],
     "review_if": "users keep parsing the text output"},
    {"id": "DEC-0002", "title": "Invalid UTF-8 input is counted as bytes", "state": "proposed", "kind": "product",
     "body": "A byte sequence that is not valid UTF-8 is counted byte by byte, never rejected, so wc-lite never fails on input.",
     "gain": "wc-lite never fails on input, as GNU wc does.",
     "risk": "Counts of characters differ from tools that replace bad bytes.",
     "size": ("XS", "a few lines in one mission"), "from": "QST-0004", "authorizes": [],
     "delta": [("+", "Product", "Glossary", "TRM-0005", "Byte: an invalid sequence counts one per byte", "")],
     "review_if": "a user reports counts that differ from GNU wc on the same bytes"},
    {"id": "DEC-0005", "title": "Bet on the command line: flags, wrapping, a table", "state": "accepted",
     "kind": "product", "body": "Bet on PIT-0001, PIT-0002 and PIT-0007, in one delivery: flags choose the counts, "
                                "--wrap wraps, several files print as a table.",
     "gain": "Scripts stop cutting counts out with awk; narrow terminals read the output.",
     "risk": "Flag order differs between GNU and BSD (RES-0002): we follow GNU.",
     "size": ("M", "3 missions"), "from": "PIT-0001",
     "authorizes": ["bet on PIT-0001", "bet on PIT-0002", "bet on PIT-0007", "delivery DLV-0003"],
     "delta": [("+", "Product", "Features", "FEAT-0006", "Choose what to print", "proposed"),
               ("+", "Product", "Features", "FEAT-0007", "Wrap long lines", "proposed"),
               ("+", "Product", "Features", "FEAT-0008", "Print several files as a table", "proposed")],
     "supersedes": "DEC-0003", "review_if": "a user asks for BSD's order"},
    {"id": "DEC-0001", "title": "std-only Rust library", "state": "accepted", "kind": "architecture",
     "body": "No dependency. Every function has unit tests, run with cargo test.",
     "gain": "Small binary, fast build, nothing to audit or update.",
     "risk": "Some algorithms (Unicode, argument parsing) are written by hand.",
     "size": ("S", "the setup of the repository"), "from": "human", "authorizes": [],
     "delta": [("+", "Architecture", "Libraries", "Rust stable", "toolchain, adopt", ""),
               ("+", "Architecture", "Conventions", "CNV-0001", "std only: no crate in Cargo.toml", ""),
               ("+", "Architecture", "Tools", "rustfmt, clippy", "adopt", "")],
     "review_if": "a needed algorithm costs more than a mission to write by hand"},
    {"id": "DEC-0003", "title": "Counts are printed on one line", "state": "superseded", "kind": "product",
     "body": "Lines, words and characters on one line, in that order.", "gain": "One format to parse.",
     "risk": "No way to ask for one count.", "size": ("XS", "part of one mission"), "from": "human",
     "authorizes": [], "delta": [], "superseded_by": "DEC-0005"},
    {"id": "DEC-0004", "title": "Use a third-party Unicode segmentation crate", "state": "rejected", "kind": "architecture",
     "body": "Use unicode-segmentation to find word boundaries.", "gain": "Word boundaries for free.",
     "risk": "Breaks DEC-0001; a crate to follow.", "size": ("XS", "part of one mission"), "from": "BEN-0002",
     "authorizes": [], "delta": [("+", "Architecture", "Libraries", "unicode-segmentation", "adopt", "")],
     "why_not": "Rejected: DEC-0001 keeps the library std-only; BEN-0002 chose a generated table."},
]
DECISION_SIZES = {"XS": "dim", "S": "green", "M": "yellow", "L": "orange", "XL": "red"}
# Initiatives: the strategic level, as Linear's. The result aimed at over a period, how it
# is measured, its target and where it stands. A pitch and a delivery name the initiative
# they serve; the measure says whether the work reached it.
# draft → planned (only an accepted decision plans it) → active → review → achieved, or dropped.
# The review is the big look at the end of the period: is the target reached, and was it worth it?
INITIATIVE_STYLE = {"draft": "dim", "planned": "dim", "active": "yellow", "review": "accent", "achieved": "green",
                    "dropped": "faint"}
INITIATIVES = [
    {"id": "INI-0004", "title": "Counting is fast on large files", "state": "draft", "period": "2027 Q2", "age": "1h",
     "why": "Log files of several GB are counted in CI; wc-lite is 1.4 times slower than GNU wc there (RES-0003).",
     "measure": "seconds to count 1 GB, against GNU wc", "now": 1.4, "target": 1.0, "unit": "x",
     "history": [1.4], "lower": True},
    {"id": "INI-0005", "title": "Machine-readable output for scripts", "state": "planned", "period": "2027 Q2",
     "age": "3h", "why": "Scripts parse the counts with awk and break when the spacing changes.",
     "measure": "scripts of the corpus that parse --json", "now": 0, "target": 10, "unit": "", "history": [0]},
    {"id": "INI-0001", "title": "wc-lite is safe in scripts", "state": "active", "period": "2027 Q1", "age": "2d",
     "why": "Most users call wc-lite from shell scripts. A change of spacing or an unread stdin breaks them.",
     "measure": "script scenarios that pass", "now": 12, "target": 20, "unit": "",
     "history": [4, 5, 5, 7, 8, 8, 10, 12]},
    {"id": "INI-0002", "title": "Counts match GNU wc on any input", "state": "active", "period": "2027 Q1", "age": "2d",
     "why": "A count that differs from GNU wc is reported as a bug, whatever the reason.",
     "measure": "differential tests that agree with GNU wc", "now": 1811, "target": 1823, "unit": "",
     "history": [1702, 1744, 1760, 1790, 1798, 1811]},
    {"id": "INI-0003", "title": "Greet anyone", "state": "review", "period": "2026 Q4", "age": "1w",
     "why": "The first library, to try the factory on.", "measure": "greet functions released", "now": 2,
     "target": 2, "unit": "", "history": [0, 1, 2]},
    {"id": "INI-0000", "title": "The factory runs its first mission", "state": "achieved", "period": "2026 Q3",
     "age": "2mo", "why": "Prove the loop end to end before anything else.", "measure": "missions merged",
     "now": 1, "target": 1, "unit": "", "history": [0, 1]},
]
INITIATIVE_GLYPH = {"draft": G["draft"], "planned": G["planned"], "active": G["running"], "review": G["review"],
                    "achieved": G["done"], "dropped": "⊘" if not ASCII else "x"}


def ini_frac(o):
    """How far the measure is toward its target, 1 when reached, for a higher or a lower target."""
    if o.get("lower"):
        return min(1.0, o["target"] / max(o["now"], 1e-9))
    return min(1.0, o["now"] / max(1, o["target"]))


def initiative(oid):
    return next((o for o in INITIATIVES if o["id"] == oid), None)


# A delivery is the unit of delivery (DEC-0048's initiative, renamed): one goal, its missions,
# its drive. It is born from a bet on one or more pitches, or from the steward gathering
# tickets, or from the human. A pitch never holds missions: the bet hands them to a delivery.
# Unlike Blume's delivery, which is closer to our mission, it groups missions.
DELIVERIES = [
    {"id": "DLV-0000", "title": "Say hello", "state": "review", "age": "2h", "initiative": "INI-0003",
     "origin": ("human", []),
     "body": "greet prints a greeting, with a name or without one.",
     "missions": ["MIS-0001", "MIS-0002", "MIS-0004"]},
    {"id": "DLV-0001", "title": "Greetings", "state": "active", "age": "2h", "initiative": "INI-0003",
     "origin": ("human", []),
     "body": "Everything greet says, and how it changes when two missions disagree.",
     "missions": ["MIS-0005", "MIS-0006", "MIS-0007", "MIS-0008", "MIS-0009"]},
    {"id": "DLV-0002", "title": "Counting", "state": "active", "age": "1h", "initiative": "INI-0002",
     "origin": ("steward", ["DEF-0001", "DEF-0002", "ALR-0001"]),
     "body": "Lines, words and characters counted right, whatever the input.",
     "missions": ["MIS-0003", "MIS-0010"]},
    {"id": "DLV-0003", "title": "Command line", "state": "active", "age": "4m", "initiative": "INI-0001",
     "origin": ("pitch", ["PIT-0001", "PIT-0002", "PIT-0007"]),
     "body": "Flags and output layout for people who live in a terminal.",
     "missions": ["MIS-0011", "MIS-0012", "MIS-0013"]},
    {"id": "DLV-0004", "title": "Harden counting against hostile input", "state": "draft", "age": "6m",
     "initiative": "INI-0002", "origin": ("steward", ["RSK-0001", "DBT-0003"]),
     "body": "wc-lite must neither crash nor fill the memory, whatever the input. Gathered by the steward "
             "(SES-0040) after five missions done.",
     "missions": ["MIS-0014"]},
    {"id": "DLV-0005", "title": "JSON output", "state": "planned", "age": "3h", "initiative": "INI-0005",
     "origin": ("human", []),
     "body": "--json prints the counts as one object a file, with stable field names. The author writes "
             "its missions once it starts.",
     "missions": []},
]
# the same glyphs as an initiative's: a decision plans it, the human starts it, a review closes it
DELIVERY_STYLE = {"draft": (G["draft"], "dim"), "planned": (G["planned"], "dim"), "active": (G["running"], "yellow"),
                  "review": (G["review"], "accent"), "done": (G["done"], "green"),
                  "abandoned": ("⊘" if not ASCII else "x", "faint")}


def plan_of(oid):
    """The decision that plans an initiative or a delivery, accepted or proposed."""
    return next((d for d in DECISIONS if f"plan {oid}" in d["authorizes"]), None)


def delivery_of(mid):
    return next((i for i in DELIVERIES if mid in i["missions"]), None)


def progress(ini, width=10):
    ms = [mission(m) for m in ini["missions"]]
    done = sum(1 for m in ms if m["state"] == "done")
    k = round(done / max(1, len(ms)) * width)
    return G["on"] * k + G["off"] * (width - k), done, len(ms)


DECISION_STYLE = {"proposed": "accent", "accepted": "green", "superseded": "faint", "rejected": "red"}

# Four families on one base (id, title, body, scope, links, author), each with one job:
#   Ticket    work to do: triage, backlog, then planned, in progress and done follow the
#             mission that closes it, so nothing is kept twice
#   Question  a choice to make: routed to an agent first, to the human if it cannot answer;
#             closing it says what the answer becomes
#   Note      knowledge to keep: active or obsolete, injected by path
#   Decision  a rule (unchanged)
TICKET_TYPES = {
    "DEF": ("Bug", "red"), "DBT": ("Debt", "yellow"), "RSK": ("Risk", "orange"), "ALR": ("Incident", "red"),
    "TSK": ("Task", "accent"), "REQ": ("Request", "violet"), "QST": ("Question", "accent"),
}
TICKET_STATES = ["triage", "backlog", "shaping", "planned", "in progress", "done", "won't do"]
TICKET_STYLE = {"triage": "accent", "backlog": "dim", "shaping": "violet", "planned": "dim", "in progress": "yellow",
                "done": "green", "won't do": "faint"}
TICKET_GLYPH = {"triage": "◆", "backlog": "○", "shaping": "✧", "planned": "◌", "in progress": "◑", "done": "●",
                "won't do": "⊘"}
TICKETS = [
    {"id": "DEF-0002", "type": "DEF", "title": "A CRLF file counts each line twice", "state": "backlog",
     "priority": "high", "props": ["high", "reproduced"], "source": "user: GitHub issue #14", "age": "1h",
     "links": ["FEAT-0003", "src/lib.rs"]},
    {"id": "ALR-0001", "type": "ALR", "title": "Checks fail on master after the CRLF merge", "state": "backlog",
     "priority": "urgent", "props": ["critical"], "source": "CLI: checks on master", "age": "12m",
     "links": ["MIS-0003"]},
    {"id": "DEF-0001", "type": "DEF", "title": "count_words splits a word on a lone apostrophe", "state": "backlog",
     "priority": "medium", "props": ["medium", "reproduced"], "source": "review of MIS-0007", "age": "2h",
     "links": ["FEAT-0004", "src/lib.rs"]},
    {"id": "RSK-0001", "type": "RSK", "title": "A 2 GB file is read into memory at once", "state": "backlog",
     "priority": "high", "props": ["high", "normal use"], "source": "review of MIS-0003", "age": "3h",
     "links": ["FEAT-0003", "PIT-0003"]},
    {"id": "DBT-0003", "type": "DBT", "title": "greet's tests repeat the same three names", "state": "backlog",
     "priority": "low", "props": ["low", "XS"], "source": "review of MIS-0006", "age": "1h",
     "links": ["FEAT-0001", "tests/greet.rs"]},
    {"id": "DBT-0002", "type": "DBT", "title": "Cargo.lock is not committed", "state": "triage",
     "priority": "medium", "props": ["medium", "XS"], "source": "review of MIS-0010", "age": "3m", "links": []},
    {"id": "TSK-0001", "type": "TSK", "title": "Pin the Rust toolchain in rust-toolchain.toml", "state": "triage",
     "priority": "medium", "props": ["S"], "source": "human", "age": "8m", "links": []},
    {"id": "REQ-0001", "type": "REQ", "title": "Count what comes on standard input", "state": "backlog",
     "priority": "high", "props": [], "source": "user: GitHub issue #9", "age": "1d", "links": ["PIT-0003"]},
    {"id": "REQ-0002", "type": "REQ", "title": "Colour the counts when stdout is a terminal", "state": "backlog",
     "priority": "low", "props": [], "source": "human", "age": "2h", "links": ["PIT-0005"]},
    {"id": "DEF-0003", "type": "DEF", "title": "A byte-order mark is counted as a character", "state": "won't do",
     "priority": "low", "props": ["low"], "source": "review of MIS-0010", "age": "1d", "links": [],
     "why": "GNU wc counts it too (INI-0002)."},
    {"id": "DBT-0001", "type": "DBT", "title": "README has no usage section", "state": "backlog",
     "priority": "low", "props": ["low", "S"], "source": "review of MIS-0002", "age": "2d", "links": []},
]
# The pages under Tickets in the sidebar, one per type.
TICKET_PAGES = [("tk_QST", "QST", "Questions"), ("tk_DEF", "DEF", "Bugs"), ("tk_ALR", "ALR", "Incidents"),
                ("tk_RSK", "RSK", "Risks"), ("tk_DBT", "DBT", "Debt"), ("tk_TSK", "TSK", "Tasks"),
                ("tk_REQ", "REQ", "Requests")]
NOTE_PAGE_TYPE = {key: t for key, t, _ in TICKET_PAGES}
RESEARCH_KINDS = {"benchmark": "green", "survey": "accent", "study": "violet", "watch": "yellow"}
SKETCH_STYLE = {"active": "yellow", "in review": "accent", "settled": "green", "archived": "faint"}
# Saved views, as Linear's: each page has a few defaults and any number of the human's own.
VIEW_FIELDS = {
    "deliveries": [("state", ["draft", "planned", "active", "review", "done", "abandoned"])],
    "missions": [("state", ["draft", "ready", "running", "checks", "review", "human", "done"]),
                 ("diff", ["low", "medium", "high"])],
    "sessions": [("state", ["running", "waiting", "ended", "failed"]), ("role", ["author", "coder", "reviewer", "fixer", "product", "bench", "steward", "inspection"])],
    "decisions": [("state", ["proposed", "accepted", "superseded", "rejected"]), ("kind", list(DECISION_KINDS))],
    "drives": [("scope", ["project", "delivery", "mission", "session"]), ("state", ["active", "cleaned"])],
    "tickets": [("type", list(TICKET_TYPES)), ("status", TICKET_STATES),
                ("priority", ["urgent", "high", "medium", "low"])],
    "research": [("kind", list(RESEARCH_KINDS)), ("state", ["current", "stale"])],
    "shaping": [("state", ["idea", "exploring", "shaped", "bet", "dropped"])],
    "releases": [("state", ["planned", "frozen", "candidate", "released"])],
    "sketches": [("kind", ["prototype", "mockup", "drawing"]), ("status", list(SKETCH_STYLE))],
    "bench": [("state", ["asked", "researching", "trying", "workshop", "recommended", "decided", "dropped"]), ("kind", ["tech", "product", "process"]), ("asked_by", ["human", "product", "steward"])],
    "initiatives": [("state", list(INITIATIVE_STYLE))],
    **{key: [("status", TICKET_STATES)] for key, _, _ in TICKET_PAGES},
}
DEFAULT_VIEWS = {
    "deliveries": [("All", {}), ("In progress", {"state": {"planned", "active", "review"}}), ("Draft", {"state": {"draft"}}),
                    ("Done", {"state": {"done"}}), ("Abandoned", {"state": {"abandoned"}})],
    "missions": [("All", {}), ("Active", {"state": {"running", "checks", "review", "human"}}), ("Backlog", {"state": {"draft", "ready"}}),
                 ("Needs you", {"_needs": {True}}), ("Done", {"state": {"done"}})],
    "sessions": [("All", {}), ("Running", {"state": {"running"}}), ("Waiting", {"state": {"waiting"}}),
                 ("Ended", {"state": {"ended"}}), ("Failed", {"state": {"failed"}})],
    "decisions": [("All", {}), ("Accepted", {"state": {"accepted"}}), ("Pending", {"state": {"proposed"}}),
                  ("Expired", {"state": {"superseded"}}), ("Rejected", {"state": {"rejected"}})],
    "drives": [("All", {}), ("Active", {"state": {"active"}}), ("Project", {"scope": {"project"}}),
               ("Cleaned", {"state": {"cleaned"}})],
    "tickets": [("Open", {"status": {"triage", "backlog", "shaping", "planned", "in progress"}}),
                ("Triage", {"status": {"triage"}}), ("Backlog", {"status": {"backlog"}}),
                ("Active", {"status": {"planned", "in progress"}}), ("Bugs", {"type": {"DEF", "ALR"}}),
                ("Requests", {"type": {"REQ"}}), ("Closed", {"status": {"done", "won't do"}})],
    "research": [("All", {}), ("Benchmarks", {"kind": {"benchmark"}}), ("Watch", {"kind": {"watch"}}),
                 ("Stale", {"state": {"stale"}})],
    "shaping": [("All", {"state": {"idea", "exploring", "shaped", "bet"}}), ("To bet", {"state": {"shaped"}}),
                ("Dropped", {"state": {"dropped"}})],
    "releases": [("All", {}), ("Upcoming", {"state": {"planned", "frozen", "candidate"}}),
                 ("Released", {"state": {"released"}})],
    "sketches": [("All", {"status": {"active", "in review", "settled"}}), ("Prototypes", {"kind": {"prototype"}}),
                   ("Mockups", {"kind": {"mockup"}}), ("Archived", {"status": {"archived"}})],
    "bench": [("All", {"state": {"asked", "researching", "trying", "workshop", "recommended", "decided"}}),
              ("Open", {"state": {"asked", "researching", "trying", "workshop", "recommended"}}),
              ("To choose", {"state": {"recommended"}}), ("Decided", {"state": {"decided"}})],
    "initiatives": [("All", {"state": {"draft", "planned", "active", "review", "achieved"}}),
                    ("Active", {"state": {"active", "review"}}), ("Drafts", {"state": {"draft", "planned"}}),
                    ("Achieved", {"state": {"achieved"}}), ("Dropped", {"state": {"dropped"}})],
    **{key: [("Open", {"status": {"triage", "backlog", "shaping", "planned", "in progress"}}),
             ("Closed", {"status": {"done", "won't do"}})] for key, _, _ in TICKET_PAGES},
}
# Research: what was learnt outside the code, with its sources and when it was last checked.
# It feeds pitches, benches, sketches and decisions; a watch is research kept up to date.
RESEARCH = [
    {"id": "RES-0001", "title": "GNU wc, busybox wc and uutils on flags and stdin", "kind": "benchmark",
     "state": "current", "checked": "2d", "by": "product",
     "finding": "All three read stdin when no file is named; only GNU accepts - as stdin among files.",
     "sources": ["GNU coreutils 9.4 manual, wc", "busybox 1.36 wc.c", "uutils 0.0.27 wc"],
     "feeds": ["PIT-0001", "PIT-0003", "BEN-0002", "BEN-0006"]},
    {"id": "RES-0002", "title": "How GNU wc orders counts when several flags are given", "kind": "study",
     "state": "current", "checked": "1d", "by": "product",
     "finding": "Lines, words, characters, bytes, max line length: always this order, whatever the flags' order.",
     "sources": ["GNU coreutils wc.c", "POSIX wc"], "feeds": ["PIT-0001", "FEAT-0006", "BEN-0003", "SKT-0005"]},
    {"id": "RES-0003", "title": "Timing wc-lite against GNU wc on the corpus", "kind": "benchmark",
     "state": "stale", "checked": "3w", "by": "coder of MIS-0010",
     "finding": "wc-lite was 1.4 times slower on 1 GB; measured before the generated word table.",
     "sources": ["hyperfine 1.19 runs, corpus of scripts/corpus.sh"], "feeds": ["hyperfine"]},
    {"id": "RES-0004", "title": "Argument parsers for a small Rust CLI", "kind": "survey",
     "state": "current", "checked": "4h", "by": "bench",
     "finding": "clap 1.1 MB and 9 s; lexopt and pico-args small but crates; by hand about 20 lines for 3 flags.",
     "sources": ["crates.io pages", "spikes SES-0031 and SES-0032"], "feeds": ["BEN-0003", "clap"]},
    {"id": "RES-0005", "title": "JSON output conventions: jc, nushell, jq-friendly tools", "kind": "watch",
     "state": "current", "checked": "1w", "by": "coder of MIS-0012",
     "finding": "One object per input, snake_case fields, totals as a last object with a null name.",
     "sources": ["jc 1.25 docs", "nushell 0.99 to json", "GNU coreutils issues on --json"],
     "feeds": ["PIT-0004", "BEN-0004", "SKT-0003"]},
]
RESEARCH_STYLE = {"current": "green", "stale": "orange"}
# Pitfalls: what breaks if you do not know it, tied to the paths it concerns and injected
# into the sessions that touch them. A pitfall whose path is gone is reported by the check.
PITFALLS = [
    {"id": "TRP-0001", "title": "A lone CR is a line end too, not only CRLF", "paths": ["src/lib.rs"],
     "from": "QST-0005", "links": ["TRM-0003", "src/lib.rs"], "cites": "src/lib.rs:41-58 #a1f3",
     "confirmed": "MIS-0003, 1h ago"},
    {"id": "TRP-0002", "title": "cargo test runs doc tests: an example in a comment must compile",
     "paths": ["src/lib.rs"], "from": "review of MIS-0005", "links": ["src/lib.rs"], "cites": "src/lib.rs:12-20 #77c0",
     "confirmed": "MIS-0007, 2d ago", "stale": "cited lines changed in MIS-0008, not confirmed since"},
    {"id": "TRP-0003", "title": "Drop the stdin lock before reading a file argument", "paths": ["src/stdin.rs"],
     "from": "spike SES-0041", "links": ["src/stdin.rs"], "cites": "src/stdin.rs", "confirmed": "spike SES-0041, 3d ago"},
]
# A question is a ticket: someone lacked what they needed, which is work to do. It is routed to
# an agent first; closing it says where the answer goes, so the gap is filled for the next one.
for _q in QUESTION_LIST:
    _q.update({"type": "QST", "priority": "high" if _q.get("blocking", True) else "medium",
               "props": [], "source": f"{_q['asked_by']} of {_q['mission']}", "links": [_q["mission"]]})


def ticket(tid):
    return next((t for t in TICKETS if t["id"] == tid), None)


def closer_of(tid):
    """The mission that closes a ticket, if any: a mission declares `closes`, as `Fixes #12`."""
    return next((m for m in MISSIONS if tid in m.get("closes", [])), None)


def ticket_status(t):
    """planned, in progress and done follow the mission that closes the ticket; a request in
    shaping follows its pitch. Only triage, backlog and won't do are written by hand."""
    if t["type"] == "QST":  # open until answered or assumed, then done: its answer went somewhere
        return "triage" if t["state"] == "open" else "done"
    if t["state"] in ("triage", "won't do"):
        return t["state"]
    m = closer_of(t["id"])
    if m:
        return "done" if m["state"] == "done" else ("planned" if m["state"] in ("draft", "ready") else "in progress")
    if t["type"] == "REQ" and any(link.startswith("PIT-") for link in t["links"]):
        return "shaping"
    return t["state"]


TICKETS += QUESTION_LIST
for _t in TICKETS:
    _t["status"] = ticket_status(_t)

# ---------------------------------------------------------------- the product spec (proposal)
# What the product is now. It lives in the store, beside the decisions; only deltas that
# missions carry, checked by the reviewer, change it. PRODUCT.md is generated from it.
IDENTITY = {
    "vision": "Count what is in a text file in one glance, and greet whoever runs it.",
    "for": ["People who live in a terminal and pipe text around", "Scripts that need counts they can parse"],
    "problem": "wc's flags and output differ between systems; scripts break when they move.",
    "principles": ["Same counts on every system, over clever ones",
                   "std only, over a faster crate (DEC-0001)",
                   "Never fail on input: count bytes rather than refuse (DEC-0002)"],
    "non_goals": ["Not a full wc clone: no --files0-from, no --max-line-length",
                  "Not interactive: no TUI, no prompts", "No configuration file"],
}
FEATURE_STYLE = {"proposed": "accent", "building": "yellow", "live": "green", "deprecated": "orange", "removed": "faint"}
FEATURES = [
    {"id": "FEAT-0001", "title": "Greeting", "status": "live", "release": "v0.1.0",
     "outcome": "A person who runs greet NAME is greeted by name.",
     "behaviour": ["greet returns a greeting with the name", "an empty name is greeted as 'you'"],
     "out": ["no localisation"], "terms": ["TRM-0004"], "decisions": ["DEC-0001"],
     "paths": ["src/lib.rs"], "proofs": ["unit:greet"],
     "missions": ["MIS-0001", "MIS-0004", "MIS-0005", "MIS-0006", "MIS-0007", "MIS-0008"]},
    {"id": "FEAT-0002", "title": "Farewell", "status": "live", "release": "v0.1.0",
     "outcome": "A person who runs farewell NAME is told goodbye by name.",
     "behaviour": ["farewell mirrors greet"], "out": [], "terms": ["TRM-0004"], "decisions": ["DEC-0001"],
     "paths": ["src/lib.rs"], "proofs": ["unit:farewell"], "missions": ["MIS-0002"]},
    {"id": "FEAT-0003", "title": "Count lines", "status": "live", "release": "v0.1.0",
     "outcome": "A file written on any system gives the same line count.",
     "behaviour": ["LF, CRLF and a lone CR each end one line", "a last line without an end is counted"],
     "out": ["no line-length statistics"], "terms": ["TRM-0001", "TRM-0003"], "decisions": ["DEC-0002"],
     "paths": ["src/lib.rs"], "proofs": ["unit:lines", "tui:crlf-file"], "missions": ["MIS-0003"]},
    {"id": "FEAT-0004", "title": "Count words", "status": "building", "release": "v0.3.0",
     "outcome": "Accented and non-Latin text is counted like ASCII.",
     "behaviour": ["words split on Unicode word boundaries", "invalid UTF-8 counts byte by byte"],
     "out": ["no language-specific segmentation"], "terms": ["TRM-0001", "TRM-0002"],
     "decisions": ["DEC-0001", "DEC-0002"], "paths": ["src/lib.rs"], "proofs": ["unit:words"],
     "missions": ["MIS-0010"]},
    {"id": "FEAT-0005", "title": "Count characters", "status": "live", "release": "v0.1.0",
     "outcome": "The character count matches what a person sees, not the bytes.",
     "behaviour": ["counts Unicode scalar values"], "out": ["no grapheme clusters"],
     "terms": ["TRM-0001"], "decisions": [], "paths": ["src/lib.rs"], "proofs": [], "missions": []},
    {"id": "FEAT-0006", "title": "Choose what to print", "status": "proposed", "release": "v0.4.0",
     "outcome": "A script asks for only the counts it needs, in a fixed order.",
     "behaviour": ["-l, -w and -c print one count each", "several flags print in the order l, w, c"],
     "out": ["no --format"], "terms": ["TRM-0001"], "decisions": [], "paths": ["src/main.rs", "src/args.rs"],
     "proofs": ["tui:flags-order"], "missions": ["MIS-0011"], "pitch": "PIT-0001"},
    {"id": "FEAT-0007", "title": "Wrap long lines", "status": "proposed", "release": "v0.4.0",
     "outcome": "Output stays readable in a narrow terminal.",
     "behaviour": ["--wrap N wraps at N columns, 80 by default"], "out": ["no hyphenation"],
     "terms": [], "decisions": [], "paths": ["src/lib.rs", "src/main.rs"], "proofs": ["tui:wrap-80"],
     "missions": ["MIS-0012"], "pitch": "PIT-0002"},
    {"id": "FEAT-0009", "title": "Aligned table", "status": "building", "release": "v0.4.0",
     "outcome": "Counts of several files read as one aligned table.",
     "behaviour": ["one row per file and a total row", "columns aligned on the widest count",
                   "a file name longer than the room left is cut with …"],
     "out": ["no colour"], "terms": ["TRM-0001"], "decisions": [], "paths": ["src/main.rs"],
     "proofs": ["frame:table-80", "frame:table-40", "bench:many-files"], "missions": ["MIS-0013"]},
    {"id": "FEAT-0008", "title": "Shout", "status": "proposed", "release": "v0.4.0",
     "outcome": "A greeting can be shouted, in upper case.",
     "behaviour": ["shout returns the greeting in upper case"], "out": [], "terms": ["TRM-0004"],
     "decisions": ["DEC-0001"], "paths": ["src/lib.rs"], "proofs": ["unit:shout"], "missions": ["MIS-0009"]},
]
TERMS = [
    {"id": "TRM-0001", "term": "Count", "def": "A number of lines, words or characters in one input, never of bytes unless the input is not UTF-8.",
     "not": "Not a statistic: no averages, no lengths."},
    {"id": "TRM-0002", "term": "Word", "def": "A run between two Unicode word boundaries that holds a letter or a digit.",
     "not": "Not a run between spaces: 'l'école' is one word."},
    {"id": "TRM-0003", "term": "Line end", "def": "LF, CRLF or a lone CR. Each ends exactly one line.",
     "not": "CRLF is one line end, not two."},
    {"id": "TRM-0004", "term": "Greeting", "def": "The sentence greet returns: a salutation, the name, an exclamation mark.",
     "not": "Not a log line: it goes to stdout only."},
]
COMPONENTS = [
    {"id": "CMP-0001", "name": "counting library", "path": "src/lib.rs", "does": "counts lines, words and characters; greets",
     "uses": []},
    {"id": "CMP-0002", "name": "command line", "path": "src/main.rs, src/args.rs", "does": "reads flags and files, prints counts",
     "uses": ["CMP-0001"]},
    {"id": "CMP-0003", "name": "tests", "path": "tests/", "does": "unit tests and terminal scenarios (proofs)",
     "uses": ["CMP-0001", "CMP-0002"]},
]
TECH_RINGS = [("adopt", "green"), ("trial", "accent"), ("assess", "yellow"), ("hold", "orange")]
# Libraries: the toolchain and the crates the code is built with, each on a ring of the tech radar.
TECH = [
    {"name": "Rust stable, edition 2021", "kind": "toolchain", "ring": "adopt", "why": "DEC-0001"},
    {"name": "clap", "kind": "crate", "ring": "assess", "why": "RES-0002"},
    {"name": "unicode-segmentation", "kind": "crate", "ring": "hold", "why": "DEC-0004"},
]
# Tools: what works on the code without being part of it, where each runs (on the human's
# machine, in the checks, in the agents' sessions), on the same radar as the libraries.
TOOLS = [
    {"name": "rustfmt", "does": "formats the code", "where": ["local", "checks", "sessions"],
     "ring": "adopt", "why": "DEC-0001", "version": "toolchain"},
    {"name": "clippy", "does": "lints, -D warnings", "where": ["local", "checks", "sessions"],
     "ring": "adopt", "why": "DEC-0001", "version": "toolchain"},
    {"name": "cargo-nextest", "does": "runs the tests in parallel", "where": ["checks"],
     "ring": "trial", "why": "OPT-0003", "version": "0.9.85"},
    {"name": "gh", "does": "pull requests and runs from the factory", "where": ["sessions"],
     "ring": "adopt", "why": "DEC-0064", "version": "2.63"},
    {"name": "hyperfine", "does": "times wc-lite against GNU wc", "where": ["local"],
     "ring": "assess", "why": "RES-0003", "version": "1.19"},
]
# Conventions: how the code is written here, each with where it comes from and what enforces
# it. A convention only a review enforces costs a finding each time it is broken; the check
# names the ones broken often enough that a lint should take over.
CONVENTIONS = [
    {"id": "CNV-0001", "rule": "std only: no crate in Cargo.toml", "why": "DEC-0001",
     "enforced": "architecture check", "paths": "Cargo.toml", "broken": 0},
    {"id": "CNV-0002", "rule": "No unwrap, panic or unchecked index outside tests", "why": "CLAUDE.md",
     "enforced": "clippy", "paths": "src/", "broken": 1},
    {"id": "CNV-0003", "rule": "Errors are an enum per module; main maps each to an exit code", "why": "DEC-0003",
     "enforced": "review", "paths": "src/", "broken": 3},
    {"id": "CNV-0004", "rule": "#[expect(lint, reason)], never #[allow]", "why": "CLAUDE.md",
     "enforced": "clippy", "paths": "src/, tests/", "broken": 0},
    {"id": "CNV-0005", "rule": "Exhaustive match on our enums, no _ arm", "why": "CLAUDE.md",
     "enforced": "review", "paths": "src/", "broken": 1},
    {"id": "CNV-0006", "rule": "A terminal scenario per feature, named after its id", "why": "DEC-0005",
     "enforced": "product check", "paths": "tests/", "broken": 0},
    {"id": "CNV-0007", "rule": "Comments say why, never what", "why": "CLAUDE.md",
     "enforced": "review", "paths": "src/", "broken": 2},
]
# Third parties: the services the project and the factory depend on, what each is used for,
# what it costs, and what leaving it would take.
THIRD_PARTIES = [
    {"name": "GitHub", "use": "repository, pull requests, Actions on free runners, issues", "ring": "adopt",
     "why": "DEC-0064", "cost": "free: public repository", "exit": "a git host with CI and an API"},
    {"name": "Anthropic API (Claude)", "use": "every agent session: opus, sonnet, haiku", "ring": "adopt",
     "why": "DEC-0011", "cost": "$212 this month", "exit": "the roles' skills are plain files; the CLI runs any agent"},
    {"name": "crates.io", "use": "the toolchain's registry; no crate is used (DEC-0001)", "ring": "hold",
     "why": "DEC-0001", "cost": "free", "exit": "-"},
    {"name": "Unicode data files", "use": "UAX #29 word boundary tables, generated at build", "ring": "adopt",
     "why": "BEN-0002", "cost": "free", "exit": "pinned to Unicode 15.1"},
]


# A bench is a pipeline for a rational decision: a problem goes in, technical, product or
# process, and a choice comes out with its reasons. It frames the problem (constraints from
# the decisions, weighted criteria), researches, lists the options, tries the survivors
# (a spike session each for code, a sketch for product), then holds a workshop with the
# human: the human answers here or from their own Claude, the bench reworks, and it loops
# until the human is satisfied. It then recommends; a human decides, and the choice is
# written as a proposed decision (MADR) and the entries it changes.
BENCH_STAGES = ["Frame", "Research", "Options", "Try", "Workshop", "Recommend", "Decide"]
BENCH_STAGE = {"asked": 0, "researching": 1, "trying": 3, "workshop": 4, "recommended": 5, "decided": 6, "dropped": 6}
BENCH_STYLE = {"asked": "dim", "researching": "yellow", "trying": "accent", "workshop": "accent", "recommended": "violet",
               "decided": "green", "dropped": "faint"}
BENCHES = [
    {"id": "BEN-0006", "title": "Read standard input when no file is named", "state": "workshop", "age": "25m",
     "kind": "product", "asked_by": "product", "for": ["PIT-0003", "SKT-0002"],
     "problem": "wc-lite counts named files. At the end of a pipe it gets no name. What should it read, and "
                "what should it do when nothing is piped and stdin is a terminal?",
     "constraints": [("DEC-0001", "std only, no crate"), ("RES-0001", "GNU wc reads stdin when no file is named"),
                     ("you", "a script must never hang waiting on a terminal")],
     "criteria": [("never hangs in a script", "must"), ("works like GNU wc", "high"), ("explicit", "low")],
     "research": ["RES-0001"],
     "candidates": [
         {"name": "explicit dash (SKT-0002 A)", "verdict": "spiked", "session": None, "measures": {}, "score": 5,
          "note": "clear, but every pipe needs the dash; unlike GNU wc"},
         {"name": "read stdin when no file (SKT-0002 B)", "verdict": "spiked", "session": None, "measures": {},
          "score": 7, "note": "GNU wc's behaviour; hangs when run alone in a terminal"},
         {"name": "B, refused when stdin is a terminal (SKT-0002 C)", "verdict": "trying", "session": "SES-0041",
          "measures": {"lines": "12", "tests": "6/6"}, "score": None,
          "note": "added in round 2; std::io::IsTerminal, stable since Rust 1.70"},
     ],
     "workshop": [("bench", "SES-0040", "Two options sketched in SKT-0002: A, an explicit dash; B, stdin when no "
                   "file is named, as GNU wc does.", ""),
                  ("you", "your Claude", "B, but a script that pipes nothing must not hang. What happens when "
                   "stdin is a terminal?", "a must: never hangs in a script; a third option, C"),
                  ("bench", "SES-0041", "C sketched as SKT-0002 variant C and spiked: 12 lines on std only, "
                   "6 of 6 scenarios pass, refused with 'wc-lite: no input' in a terminal.", "")],
     "waiting": True, "recommend": None},
    {"id": "BEN-0003", "title": "Parse the command-line flags", "state": "recommended", "age": "40m",
     "kind": "tech", "workshop": [("bench", "SES-0033", "Two spikes measured; only the hand-rolled parser keeps "
                                   "DEC-0001.", ""),
                                  ("you", "this view", "Fine if the messages match GNU wc's.", "a criterion: messages"),
                                  ("bench", "SES-0033", "Messages checked against GNU wc 9.4: same text.", "")],
     "waiting": False,
     "asked_by": "human", "for": ["PIT-0001", "MIS-0011"],
     "problem": "wc-lite takes -l, -w, -c, combined (-lw), --help and file names after --. The parser must "
                "refuse an unknown flag with a message that names it.",
     "constraints": [("DEC-0001", "std only, no crate"), ("RES-0002", "flags print in GNU wc's order"),
                     ("you", "an unknown flag is refused, and the message names it")],
     "criteria": [("fits the constraints", "must"), ("lines to maintain", "high"), ("error messages", "high"),
                  ("binary size", "low")],
     "research": ["RES-0004"],
     "candidates": [
         {"name": "hand-rolled on std::env::args", "verdict": "spiked", "session": "SES-0031",
          "measures": {"lines": "118", "binary": "412 kB", "build": "0.9 s", "tests": "14/14"}, "score": 9,
          "note": "combined flags take 20 lines; messages are ours"},
         {"name": "lexopt", "verdict": "spiked", "session": "SES-0032",
          "measures": {"lines": "64", "binary": "431 kB", "build": "2.1 s", "tests": "14/14"}, "score": 6,
          "note": "half the lines, but a crate: needs DEC-0001 revisited"},
         {"name": "clap (derive)", "verdict": "dropped", "session": None, "measures": {}, "score": None,
          "note": "research: 1.1 MB binary and 9 s build for 3 flags; breaks DEC-0001"},
         {"name": "pico-args", "verdict": "dropped", "session": None, "measures": {}, "score": None,
          "note": "research: no combined short flags (-lw)"},
     ],
     "recommend": {"choice": "hand-rolled on std::env::args",
                   "why": "the only candidate that keeps DEC-0001; 118 lines and 14 of 14 scenario tests pass",
                   "confidence": "high: two spikes measured with the same script",
                   "then": ["DEC-0005 proposed: flags are parsed by hand, on std only",
                            "tech radar: hand-rolled flags adopt, lexopt assess, clap hold"]}},
    {"id": "BEN-0004", "title": "Write the JSON output", "state": "trying", "age": "12m", "kind": "tech",
     "workshop": [], "waiting": False,
     "asked_by": "product", "for": ["PIT-0004"],
     "problem": "--json prints one object per file, as SKT-0003's variant A. Names of files that are not "
                "UTF-8 must survive.",
     "constraints": [("DEC-0001", "std only, no crate"), ("SKT-0003", "the shape of variant A")],
     "criteria": [("fits the constraints", "must"), ("escapes correctly", "must"), ("speed on 1 000 files", "medium")],
     "research": ["RES-0005"],
     "candidates": [
         {"name": "a small writer on std::fmt", "verdict": "trying", "session": "SES-0034",
          "measures": {"lines": "71", "tests": "9/12"}, "score": None, "note": "escaping of control characters left"},
         {"name": "serde_json", "verdict": "dropped", "session": None, "measures": {}, "score": None,
          "note": "research: on hold by DEC-0001"},
         {"name": "miniserde", "verdict": "dropped", "session": None, "measures": {}, "score": None,
          "note": "research: a crate as well, and no raw bytes for names"},
     ], "recommend": None},
    {"id": "BEN-0005", "title": "Read a 2 GB file without holding it in memory", "state": "researching", "age": "5m",
     "kind": "tech", "workshop": [], "waiting": False,
     "asked_by": "steward", "for": ["RSK-0001"],
     "problem": "wc-lite reads the whole file before counting. A 2 GB file takes 2 GB of memory.",
     "constraints": [("DEC-0001", "std only, no crate"), ("TRM-0003", "a CRLF split across two chunks is one line end")],
     "criteria": [("memory under 16 MB", "must"), ("speed", "high")],
     "research": [],
     "candidates": [
         {"name": "BufReader in 64 kB chunks", "verdict": "candidate", "session": None, "measures": {}, "score": None, "note": ""},
         {"name": "memmap2", "verdict": "candidate", "session": None, "measures": {}, "score": None,
          "note": "a crate, and unsafe"},
     ], "recommend": None},
    {"id": "BEN-0002", "title": "Find word boundaries in Unicode text", "state": "decided", "age": "3d",
     "kind": "tech", "workshop": [("bench", "SES-0012", "The generated table passes the whole UAX #29 file.", ""),
                                  ("you", "this view", "Chosen.", "")], "waiting": False,
     "asked_by": "human", "for": ["FEAT-0004"],
     "problem": "A word is a run between two Unicode word boundaries (TRM-0002).",
     "constraints": [("DEC-0001", "std only, no crate")],
     "criteria": [("UAX #29 tests pass", "must")],
     "research": ["RES-0001"],
     "candidates": [
         {"name": "a table generated from UAX #29 data", "verdict": "chosen", "session": "SES-0012",
          "measures": {"lines": "240", "tests": "1 823/1 823"}, "score": 8, "note": ""},
         {"name": "unicode-segmentation", "verdict": "dropped", "session": None, "measures": {}, "score": None,
          "note": "breaks DEC-0001"},
     ],
     "recommend": {"choice": "a table generated from UAX #29 data", "why": "passes the whole UAX #29 test file",
                   "confidence": "high", "then": ["DEC-0004 rejected the crate"]}},
]
BENCH_VERDICT = {"spiked": "accent", "trying": "yellow", "dropped": "faint", "candidate": "dim", "chosen": "green"}

# The product delta each mission carries: + adds a feature, ~ changes one, - removes one.
MISSION_DELTA = {"MIS-0011": [("+", "FEAT-0006")], "MIS-0012": [("+", "FEAT-0007")], "MIS-0009": [("+", "FEAT-0008")],
                 "MIS-0010": [("~", "FEAT-0004")], "MIS-0013": [("+", "FEAT-0009")], "MIS-0003": [("~", "FEAT-0003")], "MIS-0008": [("~", "FEAT-0001")]}


def stack_check():
    """What `minifactory architecture check` would report: a component whose path is gone, a
    library or tool no decision backs, a convention reviews keep finding broken."""
    # a convention a lint could enforce comes first: it is the one finding that saves reviews
    out = [(c["id"], f"broken {c['broken']} times in reviews: a lint could enforce it")
           for c in CONVENTIONS if c["enforced"] == "review" and c["broken"] >= 3]
    tree = {"src/lib.rs", "src/main.rs", "tests/"}
    for x in PITFALLS:
        if x.get("stale"):
            out.append((x["id"], x["stale"]))
        for path in x["paths"]:
            if path not in tree:
                out.append((x["id"], f"{path} does not exist: obsolete, or a path to fix"))
    for c in COMPONENTS:
        for path in c["path"].split(", "):
            if path not in tree:
                out.append((c["id"], f"{path} does not exist"))
    for t in TECH + TOOLS:
        if not t["why"].startswith("DEC-"):
            out.append((t["name"], f"backed by {t['why']}, not by a decision"))
    return out


def feature(fid):
    return next((f for f in FEATURES if f["id"] == fid), None)


def map_check():
    """What `minifactory product check` would report: the guard against a product description that rots."""
    out = []
    for f in FEATURES:
        if f["status"] == "live" and not f["proofs"]:
            out.append((f["id"], "live without an outcome check"))
    for c in TERMS:
        if not any(c["id"] in f["terms"] for f in FEATURES):
            out.append((c["id"], "no feature uses it"))
    return out


# ---------------------------------------------------------------- shaping (proposal)
# One pitch per piece of upstream work, serving an initiative. A human bet hands it to a
# delivery, whose missions the author writes; the pitch itself never holds missions.
PITCHES = [
    {"id": "PIT-0003", "title": "Count from standard input", "state": "shaped", "age": "20m", "delivery": None,
     "appetite": "1 mission",
     "problem": "Scripts pipe text into wc-lite; today it only reads files, so `cat x | wc-lite` prints nothing.",
     "solution": "With no file argument, or with -, read stdin in chunks and count as for a file.",
     "holes": ["a 2 GB stream must not be read at once (RSK-0001)", "a CR at the end of one chunk and LF at the start of the next"],
     "nogos": ["no reading of several streams at once"],
     "delta": [("+", "Count a stream", "new"), ("~", "FEAT-0003", "Count lines")],
     "research": ["RES-0001"], "sketches": ["SKT-0002"], "initiative": "INI-0001", "requests": ["REQ-0001"]},
    {"id": "PIT-0004", "title": "Machine-readable output", "state": "exploring", "age": "1h", "delivery": None,
     "appetite": "2 missions", "problem": "Scripts parse the counts with awk and break when the spacing changes.",
     "solution": "--json prints one object per file. Open: field names, and whether totals are a last object.",
     "holes": ["field names become a public contract"], "nogos": ["no YAML, no CSV"],
     "delta": [("+", "JSON output", "new")], "research": ["RES-0005"], "sketches": ["SKT-0003"],
     "initiative": "INI-0001", "requests": [], "benches": ["BEN-0004"]},
    {"id": "PIT-0005", "title": "Colour the counts", "state": "idea", "age": "2h", "delivery": None,
     "appetite": "-", "problem": "Counts are hard to tell apart at a glance.", "solution": "", "holes": [], "nogos": [],
     "delta": [], "research": [], "sketches": [], "initiative": None, "requests": ["REQ-0002"]},
    {"id": "PIT-0001", "title": "Choose what to print", "state": "bet", "age": "1h", "delivery": "DLV-0003",
     "appetite": "1 mission", "problem": "Scripts want one count; they cut the others out with awk.",
     "solution": "-l, -w and -c, combined in a fixed order whatever the order on the command line.",
     "holes": ["GNU and BSD order counts differently (RES-0002)"], "nogos": ["no --format string"],
     "delta": [("+", "FEAT-0006", "Choose what to print")], "research": ["RES-0001", "RES-0002"],
     "sketches": ["SKT-0005"], "initiative": "INI-0001", "requests": [], "benches": ["BEN-0003"]},
    {"id": "PIT-0002", "title": "Wrap long lines", "state": "bet", "age": "1h", "delivery": "DLV-0003",
     "appetite": "1 mission", "problem": "Long file names push the counts off a narrow terminal.",
     "solution": "--wrap N wraps output lines at N columns, 80 by default.", "holes": ["wide characters take two columns"],
     "nogos": ["no hyphenation"], "delta": [("+", "FEAT-0007", "Wrap long lines")], "research": [],
     "sketches": [], "initiative": "INI-0001", "requests": []},
    {"id": "PIT-0007", "title": "Print several files as a table", "state": "bet", "age": "2h", "delivery": "DLV-0003",
     "appetite": "1 mission", "problem": "With several files, the counts are hard to compare.",
     "solution": "One row per file, a total row, columns aligned on the widest count.", "holes": ["a long file name"],
     "nogos": ["no colours"], "delta": [("+", "FEAT-0009", "Aligned table")], "research": [],
     "sketches": ["SKT-0001"], "initiative": "INI-0001", "requests": []},
    {"id": "PIT-0006", "title": "An interactive mode", "state": "dropped", "age": "3h", "delivery": None,
     "appetite": "-", "problem": "Browse counts of a folder interactively.", "solution": "",
     "holes": [], "nogos": [], "delta": [], "research": [], "sketches": [], "initiative": None, "requests": [],
     "why": "Dropped: identity says not interactive."},
]
PITCH_COLUMNS = [("idea", "Idea"), ("exploring", "Exploring"), ("shaped", "Shaped"), ("bet", "Bet")]
PITCH_STYLE = {"idea": "dim", "exploring": "yellow", "shaped": "accent", "bet": "green", "dropped": "faint"}

# ---------------------------------------------------------------- sketches (proposal)
# A sketch is a permanent drive with a kind, a status and a viewer: where the product is
# built before the code. Agents of the shaping track write it; coders get it read-only in
# their context; the outcome review compares the result with its chosen variant.
SKETCHES = [
    {"id": "SKT-0001", "title": "Aligned table output", "kind": "prototype", "status": "settled",
     "age": "1h", "purpose": "Try table layouts in a real terminal before MIS-0013 writes the code.",
     "chosen": "B", "links": ["FEAT-0009", "MIS-0013", "DLV-0003"], "writers": "product", "readers": "every role",
     "variants": [("A", "counts first", ["  42  318  1904  a.txt", "   7   51   260  notes.txt"]),
                  ("B", "header and total", ["  lines  words  chars  file", "     42    318   1904  a.txt",
                                             "   1252  10245  63186  total"])],
     "files": {"README.md": ["# Aligned table output", "", "Chosen: B, with a header and a total row."],
               "variants/A.txt": ["  42  318  1904  a.txt", "   7   51   260  notes.txt"],
               "variants/B.txt": ["  lines  words  chars  file", "     42    318   1904  a.txt", "   1252  10245  63186  total"],
               "frames/40-columns.txt": ["  lines  words  chars file", "     42    318   1904 a.txt"],
               "decision.md": ["Human chose B on 2026-12-03: the header names the columns for a newcomer."]}},
    {"id": "SKT-0002", "title": "Reading standard input", "kind": "mockup", "status": "in review",
     "age": "20m", "purpose": "Compare an explicit dash with detecting a pipe, for PIT-0003.",
     "chosen": None, "links": ["PIT-0003", "FEAT-0003"], "writers": "product", "readers": "every role",
     "variants": [("A", "explicit dash", ["$ cat notes.txt | wc-lite -", "  42 lines  318 words  1904 chars"]),
                  ("B", "detect a pipe", ["$ cat notes.txt | wc-lite", "  42 lines  318 words  1904 chars"])],
     "files": {"README.md": ["# Reading standard input", "", "A: GNU and BSD both accept -.",
                             "B: friendlier, but a script that forgets a file then hangs on a terminal."],
               "variants/A.txt": ["$ cat notes.txt | wc-lite -"], "variants/B.txt": ["$ cat notes.txt | wc-lite"]}},
    {"id": "SKT-0003", "title": "Shape of the JSON output", "kind": "mockup", "status": "active",
     "age": "1h", "purpose": "Settle the field names before they become a public contract.",
     "chosen": None, "links": ["PIT-0004", "RES-0005"], "writers": "product", "readers": "every role",
     "variants": [("A", "one object per file", ['{"file":"a.txt","lines":42,"words":318}']),
                  ("B", "one document", ['{"files":[{"name":"a.txt","lines":42}],', ' "total":{"lines":42}}'])],
     "files": {"README.md": ["# Shape of the JSON output"], "variants/A.json": ['{"file":"a.txt","lines":42}'],
               "variants/B.json": ['{"files":[{"name":"a.txt","lines":42}]}']}},
    {"id": "SKT-0005", "title": "Flag order", "kind": "mockup", "status": "settled", "age": "1h",
     "purpose": "Pick the order of counts when several flags are given.", "chosen": "A",
     "links": ["PIT-0001", "FEAT-0006", "MIS-0011", "RES-0002"], "writers": "product", "readers": "every role",
     "variants": [("A", "fixed order l w c", ["$ wc-lite -c -l notes.txt", "  42 lines  1904 chars"]),
                  ("B", "command-line order", ["$ wc-lite -c -l notes.txt", "  1904 chars  42 lines"])],
     "files": {"README.md": ["# Flag order", "", "Chosen: A, as GNU wc: scripts do not depend on argument order."]}},
]


def sketch(wid):
    return next((x for x in SKETCHES if x["id"] == wid), None)


# ---------------------------------------------------------------- releases (proposal)
RELEASE_STYLE = {"planned": "dim", "frozen": "accent", "candidate": "violet", "released": "green"}
RELEASES = [
    {"id": "v0.4.0", "state": "planned", "age": "-", "deliveries": ["DLV-0003"], "missions": ["MIS-0011", "MIS-0012", "MIS-0009", "MIS-0013"],
     "commit": None, "slipped": [], "proofs": []},
    {"id": "v0.3.0", "state": "frozen", "age": "frozen 10m", "deliveries": ["DLV-0002"],
     "missions": ["MIS-0003", "MIS-0010", "MIS-0008"], "commit": None, "slipped": [("MIS-0009", "v0.4.0", "not started at the freeze")],
     "proofs": []},
    {"id": "v0.2.0", "state": "candidate", "age": "5m", "deliveries": [], "missions": ["MIS-0005", "MIS-0006", "MIS-0007"],
     "commit": "a1b2c3d", "slipped": [],
     "proofs": [("unit:greet", "passed"), ("unit:farewell", "passed"), ("unit:lines", "passed"),
                ("tui:crlf-file", "passed"), ("tui:greet-banner", "running")]},
    {"id": "v0.1.0", "state": "released", "age": "2h", "deliveries": [], "missions": ["MIS-0001", "MIS-0002", "MIS-0004"],
     "commit": "6856def", "slipped": [], "proofs": [("unit:greet", "passed"), ("unit:farewell", "passed")]},
]


def release_of(mid):
    return next((r for r in RELEASES if mid in r["missions"]), None)


def release_delta(r):
    """The product changes of the release's missions: the source of its bump and of its notes."""
    out = []
    for f in FEATURES:
        ms = [m for m in f["missions"] if m in r["missions"]]
        if not ms:
            continue
        # a feature first released here is added; one released before has changed
        out.append(("+" if f["release"] == r["id"] else "~", f["id"], f["title"]))
    return out


def release_bump(r):
    delta = release_delta(r)
    if any(k == "-" for k, _, _ in delta):
        return "major", "a feature is removed"
    if any(k == "+" for k, _, _ in delta):
        return "minor", "a feature is added"
    if delta:
        return "minor", "a feature changes behaviour"
    return "patch", "fixes only"


# ---------------------------------------------------------------- signals (proposal)
# How the factory works, not the code. Measured ones come from the CLI's own log and the
# sessions it launched; felt ones are a line an agent records. Three signals from two
# sessions make a cluster ask for an improvement; a human accepts or dismisses it.
SIGNAL_STYLE = {"forming": "dim", "needs improvement": "yellow", "proposed": "accent", "resolved": "green"}
CLUSTERS = [
    {"id": "CLU-0003", "title": "A rule given to the coder was not followed: DEC-0001 std only", "state": "proposed",
     "kind": "rule ignored", "age": "15m",
     "proposal": "Make DEC-0001 a check: add `std-only` to .minifactory/checks.toml (cargo metadata shows no dependency).",
     "signals": [("measured", "review finding: a crate was added while DEC-0001 was injected", "SES-0019", "58m"),
                 ("measured", "review finding: Cargo.toml gained [dependencies] again", "SES-0025", "20m"),
                 ("felt", "correction: the human removed the dependency by hand", "SES-0025", "18m")]},
    {"id": "CLU-0001", "title": "Checks are slow on every review round", "state": "needs improvement",
     "kind": "ci time", "age": "6m", "proposal": None,
     "signals": [("measured", "checks took 6m12s; the target cache missed 9 of 11 crates", "SES-0022", "25m"),
                 ("felt", "frustration: waited for the checks three times in one fix round", "SES-0024", "4m"),
                 ("measured", "checks took 5m48s", "SES-0026", "1m"),
                 ("reported", "tool-slow: cargo test 2m a run, ran it 9 times; corroborated, 9 runs, 18m in the events", "SES-0026", "1m")]},
    {"id": "CLU-0005", "title": "Finding where counting is decided costs a long search", "state": "forming",
     "kind": "search cost", "age": "12m", "proposal": None,
     "signals": [("reported", "search-cost: read 14 files to find where a word ends; corroborated, 14 reads", "SES-0024", "12m"),
                 ("reported", "search-cost: read 40 files for the same; contradicted, 11 reads in the events", "SES-0026", "3m")]},
    {"id": "CLU-0002", "title": "Coders write outside the mission's touches", "state": "forming", "kind": "refusal",
     "age": "40m", "proposal": None,
     "signals": [("measured", "milestone done refused: src/main.rs is outside the touches", "SES-0019", "58m"),
                 ("felt", "steering: the human said to stay in src/lib.rs", "SES-0018", "1h")]},
    {"id": "CLU-0004", "title": "Context missing: what a word is", "state": "resolved", "kind": "context missing",
     "age": "2h", "proposal": "TRM-0002 now applies to src/lib.rs: it is injected for every mission there.",
     "signals": [("measured", "review finding: the coder split words on spaces; TRM-0002 was not in its context", "SES-0005", "2h"),
                 ("felt", "correction: the human explained 'l'école' is one word", "SES-0005", "2h"),
                 ("measured", "review finding: same split in a second mission", "SES-0006", "2h")]},
]


# ---------------------------------------------------------------- telemetry (proposal)
def series(start, end, wobble, seed, n=30):
    """A fake daily rate, from start to end with some noise: what the CLI's log would give."""
    import random
    rnd = random.Random(seed)
    return [max(0.0, start + (end - start) * i / (n - 1) + rnd.uniform(-wobble, wobble)) for i in range(n)]


# Share of the human's messages to agents that carry each signal, over the last 30 days,
# with the 30 days before for the trend. The same rates as Blume's "Signal rates". A rate is
# only as good as its sample: n is shown, the trend is hidden under MIN_SAMPLE, and the
# percentile compares with the projects of this factory over 12 months, not with strangers.
SAMPLE = {"messages": 212, "projects": 3, "sessions": 64, "read": "4m"}
# The factory's flow over the last 30 days, from the CLI's log: how many missions got through
# each step at the first try, so the steps that send work back stand out.
# The factory as a production line, over the last 30 days, from the CLI's log: each station
# with the missions at it now, the share it lets through at the first try (its yield), and the
# median time a mission spends there. The station with the longest median is the bottleneck.
STATIONS = [("Queue", 2, None, 4, "dim", "ready, no session yet"), ("Coding", 2, 98, 22, "accent", "1 abandoned"),
            ("Checks", 1, 80, 6, "yellow", "8 sent back"), ("Review", 0, 82, 9, "violet", "6 fix rounds"),
            ("Your gate", 2, 97, 31, "fg", "1 sent back")]
MERGED_30D, STARTED_30D, CLEAN_30D = 39, 42, 26
# missions merged a week, and the median hours from ready to merged, over 12 weeks
THROUGHPUT = [3, 4, 2, 5, 6, 4, 7, 6, 8, 7, 9, 11]
LEAD_TIME = [9.5, 8.8, 9.1, 7.6, 7.0, 6.8, 6.1, 5.9, 5.2, 4.8, 4.1, 3.6]
# sessions a day over a year, Monday first: the factory works when the human is away too
ACTIVITY = [[0 if w < 18 else ((d * 7 + w * 3 + (w * w) % 5) % 9 if d < 5 else (w * 2 + d) % 4) * min(1, (w - 17) / 12)
             for w in range(52)] for d in range(7)]
# what stopped the line in 30 days: how often, and the hours missions spent stopped
STOPPAGES = [("waiting on your gate", 14, 9.2), ("questions to you", 6, 4.1), ("fix rounds", 6, 3.3),
             ("sent back by the checks", 8, 2.6), ("assumed answers, then contradicted", 1, 0.8)]
ANSWERS = {"agent": 11, "human": 6, "assumed": 2}
# the same rates, split by the role of the session the message went to: where to look first
RATES_BY_ROLE = [("coder", 41, 8.4, 6.1, 3.0, 1.9), ("fixer", 9, 9.8, 4.0, 3.6, 2.2), ("author", 7, 5.1, 7.6, 1.8, 0.6),
                 ("reviewer", 5, 2.3, 3.0, 1.1, 0.4), ("product", 2, 1.2, 2.5, 0.9, 0.0)]
MIN_SAMPLE = 50
# What the factory costs, from the model provider's usage and the CLI's log: the month, a
# merged mission, where the money goes by model and by operation, and each delivery against
# the appetite its pitch set.
COST = {"month": 212.0, "last_month": 248.0, "per_mission": series(5.8, 3.9, 0.4, 8, 12),
        "tokens": 1.9, "cache": 71, "daily": series(9.5, 6.8, 1.6, 11, 30),
        "models": [("sonnet", 109.0, 41), ("opus", 88.0, 7), ("haiku", 15.0, 63)],
        "operations": [("coder", 118.0), ("reviewer", 33.0), ("fixer", 21.0), ("author", 14.0), ("steward", 9.0),
                       ("bench spikes", 8.0), ("inspection", 5.0), ("product", 4.0)],
        "deliveries": [("DLV-0003", "Command line", 9.4, 12.0), ("DLV-0002", "Counting", 7.8, 6.0),
                       ("DLV-0001", "Greetings", 11.2, 15.0)],
        "missions": [("MIS-0012", "Wrap long lines", "opus", 14.6), ("MIS-0010", "Count words in Unicode", "sonnet", 6.1),
                     ("MIS-0008", "Greet with Greetings", "sonnet", 4.8), ("MIS-0003", "Fix CRLF input", "sonnet", 4.2)]}
# Where a mission's time goes, from the CLI's log and GitHub's runs: each phase from ready to
# merged. The factory's own time is what the inspection can shorten; the human's is a choice.
PHASES = [("queue", "queue", "faint"), ("coder", "coder", "accent"), ("checks", "checks", "yellow"),
          ("fix", "fix rounds", "orange"), ("review", "review", "violet"), ("human", "waits on you", "fg")]
TIME = [("MIS-0010", {"queue": 4, "coder": 22, "checks": 7, "fix": 9, "review": 0, "human": 0}, "in checks"),
        ("MIS-0003", {"queue": 2, "coder": 11, "checks": 3, "fix": 6, "review": 1, "human": 0}, "fix round 1"),
        ("MIS-0008", {"queue": 1, "coder": 8, "checks": 0, "fix": 3, "review": 2, "human": 31}, "waits on QST-0002"),
        ("MIS-0013", {"queue": 3, "coder": 14, "checks": 4, "fix": 0, "review": 2, "human": 26}, "outcome review"),
        ("MIS-0015", {"queue": 1, "coder": 6, "checks": 3, "fix": 0, "review": 1, "human": 2}, "validation"),
        ("MIS-0007", {"queue": 2, "coder": 9, "checks": 2, "fix": 0, "review": 1, "human": 0}, "merged")]
TIME_30D = {"queue": 7, "coder": 38, "checks": 11, "fix": 14, "review": 8, "human": 22}
RATES = [
    {"name": "Corrections", "glyph": "↺", "style": "violet", "now": series(11.5, 7.0, 0.3, 1), "before": 11.9, "max": 15,
     "pct": 63},
    {"name": "Steering", "glyph": "⇥", "style": "accent", "now": series(8.2, 5.4, 0.35, 2), "before": 11.2, "max": 15,
     "pct": 48},
    {"name": "Repetition", "glyph": "⟳", "style": "orange", "now": series(4.1, 2.6, 0.3, 7), "before": 4.4, "max": 8,
     "pct": 52},
    {"name": "Frustration", "glyph": "♨", "style": "red", "now": series(2.0, 1.2, 0.3, 3), "before": 5.7, "max": 6,
     "pct": 61},
]
# DEC-0087: each behaviour's precision, measured on the human's monthly sample of 50 labelled
# messages; a rate holds in aggregate, never for one session, so its interval is shown too.
RATE_PRECISION = {"Corrections": (0.86, 2.1), "Steering": (0.78, 2.4), "Repetition": (0.91, 1.6),
                  "Frustration": (0.71, 1.1)}
# What the CLI measures by itself, per mission.
MEASURES = [
    {"name": "Minutes per mission", "unit": "min", "now": series(92, 64, 8, 4, 12), "better": "down"},
    {"name": "Review rounds", "unit": "", "now": series(2.1, 1.3, 0.3, 5, 12), "better": "down"},
    {"name": "Check time", "unit": "min", "now": series(4.2, 6.0, 0.5, 6, 12), "better": "down"},
    # a question is a gap in what a session was given: answered by an agent, the knowledge was
    # there but not injected; answered by the human, it was missing
    {"name": "Questions", "unit": "", "now": series(1.6, 0.7, 0.3, 8, 12), "better": "down"},
    {"name": "CLI refusals", "unit": "", "now": series(3.0, 1.1, 0.6, 7, 12), "better": "down"},
]
# The inspection (DEC-0091, once the optimizer) reads the events, the mailbox and the
# transcripts of the sessions the CLI launched, every N missions. It proposes only what pays: an expected gain against a cost,
# a payback in missions, and a trial that measures the gain before the change is kept.
# DEC-0091: the inspection, every 50 missions or on demand: each checkpoint green, orange or red
# against the last report; what it sorted from the mailbox became tickets and improvements.
INSPECTIONS = [
    {"id": "INS-0002", "after": "MIS-0015", "age": "2h", "session": "SES-0027", "trigger": "every 50 missions",
     "sorted": "5 groups: 3 corroborated, 1 contradicted, 1 uncheckable", "made": "1 ticket, 2 improvements",
     "checks": [("Check time", "red", "6m02s", "2m40s"), ("Flaky tests", "green", "0", "1"),
                ("Time per command", "orange", "cargo test 31% of session time", "18%"),
                ("Fix rounds", "orange", "1.6 a mission", "1.3"), ("Blocks overturned", "green", "0 of 4", "1 of 5"),
                ("Questions asked twice", "green", "0", "2"), ("Knowledge freshness", "orange", "1 stale entry", "0"),
                ("Instructions size", "green", "1,410 lines of 1,600", "1,380"),
                ("Cost per mission", "green", "$1.84", "$2.10"), ("Corrections rate", "green", "7.0%", "11.9%")]},
    {"id": "INS-0001", "after": "MIS-0007", "age": "3d", "session": "SES-0011", "trigger": "asked by the human",
     "sorted": "4 groups: 2 corroborated, 2 uncheckable", "made": "2 improvements", "checks": []},
]
INS_STYLE = {"green": "green", "orange": "orange", "red": "red"}
OPT_STYLE = {"proposed": "accent", "trial": "yellow", "adopted": "green", "dismissed": "faint"}
OPTIMIZER = {"session": "SES-0027", "after": "MIS-0015", "every": 50, "read": "12 missions, 41 sessions, 4 clusters",
             "below": [("run clippy and tests in parallel", "-8 s a mission"),
                       ("shorter coder prompt", "-2% tokens, no time saved"),
                       ("skip fmt on docs-only missions", "-3 s a mission")]}
OPTIMIZATIONS = [
    {"id": "OPT-0003", "title": "Cache the target dir and run cargo-nextest in the checks", "state": "proposed", "age": "6m",
     "from": ["CLU-0001"], "baseline": "checks 6m02s median, 3.1 runs a mission (last 12 missions)",
     "gain": "about 11 min a mission, 17% of 64 min", "cost": "1 light mission, about 35 min; 2 GB of CI cache",
     "payback": "4 missions", "confidence": "high: two measured signals, same cause in 3 sessions",
     "trial": "the next 5 missions; kept if the median check time falls under 3 min",
     "measured": None},
    {"id": "OPT-0002", "title": "Make DEC-0001 an executable check", "state": "trial", "age": "1h",
     "from": ["CLU-0003"], "baseline": "a fix round caused by a new crate in 2 of the last 6 missions",
     "gain": "about 9 min a mission on average", "cost": "XS: one line in checks.toml",
     "payback": "1 mission", "confidence": "high: the rule was injected and still broken",
     "trial": "3 of 5 missions done", "measured": "0 fix round from a crate in 3 missions (was 2 in 6)"},
    {"id": "OPT-0001", "title": "Inject the glossary terms of the touched paths into the coder's context", "state": "adopted",
     "age": "2h", "from": ["CLU-0004"], "baseline": "corrections on src/lib.rs: 14% of messages",
     "gain": "fewer corrections and one review round less on counting", "cost": "about 300 tokens a session",
     "payback": "immediate", "confidence": "medium", "trial": "5 missions, done",
     "measured": "corrections on src/lib.rs 14% → 8.7%; review rounds 2.4 → 1.6"},
    {"id": "OPT-0004", "title": "Run every low-difficulty coder on the larger model", "state": "dismissed", "age": "3h",
     "from": [], "baseline": "low difficulty 31 min median", "gain": "about 4 min a mission",
     "cost": "2.1 times the tokens of a low-difficulty mission", "payback": "never at the current price",
     "confidence": "low", "trial": "-", "measured": None, "why": "Dismissed by the human: cost over gain."},
]


def context_of(s):
    """What a session was given at its start: a drive-like tree of .minifactory/ for browse()."""
    m = mission(s["mission"])
    feats = [f for f in FEATURES if s["mission"] in f["missions"]]
    terms = sorted({c for f in feats for c in f["terms"]})
    decisions = sorted({d for f in feats for d in f["decisions"]})
    notes = [n for n in PITFALLS + TICKETS if n.get("status", "active") in ("active", "backlog", "triage", "planned")
             and any(link in m["touches"] or link in [f["id"] for f in feats] for link in n["links"])]
    conventions = [c for c in CONVENTIONS if any(p.rstrip("/") in t for p in c["paths"].split(", ") for t in m["touches"])]
    brief = [f"# Brief of {s['id']}, {s['role']} of {m['id']}", "",
             "## Injected (in the prompt)",
             f"- role card: {s['role']}", f"- mission {m['id']}: {m['title']}",
             "- identity: vision, principles, non-goals",
             *[f"- {d} (must): {next((x['title'] for x in DECISIONS if x['id'] == d), '')}" for d in decisions],
             "", "## On disk (read with cat and grep)",
             *[f"- product/{f['id']}.md" for f in feats], *[f"- product/{c}.md" for c in terms],
             *[f"- {'architecture/pitfalls' if n['id'].startswith('TRP') else 'tickets'}/{n['id']}.md" for n in notes],
             *(["- architecture/conventions.md"] if conventions else []), "",
             "## On demand", "- minifactory product context <path>", "- minifactory search <words>", "",
             "Proposed decisions are not rules: do not rely on them."]
    files = {"brief.md": brief, "product/identity.md": [IDENTITY["vision"], "", *IDENTITY["principles"]]}
    for f in feats:
        files[f"product/{f['id']}.md"] = [f"# {f['id']} {f['title']} ({f['status']})", "", f["outcome"], "",
                                      *[f"- {b}" for b in f["behaviour"]]]
    for c in terms:
        cc = next(x for x in TERMS if x["id"] == c)
        files[f"product/{c}.md"] = [f"# {cc['term']}", "", cc["def"], "", cc["not"]]
    for d in decisions:
        dd = next(x for x in DECISIONS if x["id"] == d)
        files[f"decisions/{d}.md"] = [f"# {d} {dd['title']}", f"status: {dd['state']}", "", dd["body"]]
    for n in notes:
        if n["id"].startswith("TRP"):
            files[f"architecture/pitfalls/{n['id']}.md"] = [f"# {n['title']}", f"pitfall, from {n['from']}"]
        else:
            files[f"tickets/{n['id']}.md"] = [f"# {n['title']}", f"{TICKET_TYPES[n['type']][0]}, {n['status']}"]
    if conventions:
        files["architecture/conventions.md"] = [f"- {c['id']} {c['rule']} ({c['enforced']})" for c in conventions]
    for wid in m.get("sketches", []):
        ws = sketch(wid)
        for path, lines in ws["files"].items():
            files[f"sketches/{wid}/{path}"] = lines
        brief.insert(brief.index("## On demand") - 1, f"- sketches/{wid}/ ({ws['title']}, chosen {ws['chosen']})")
    files["drive/README.md"] = ["The mission's drive, the only writable folder here."]
    h = format(abs(hash(s["id"])) % 0xFFFFFFF, "07x")
    return {"id": ".minifactory", "state": "active", "files": files, "head": h, "saves": [(h, s["id"], "")]}

DRIVES = [
    {"id": "DRV-0008", "name": "MIS-0008", "mission": "MIS-0008", "scope": "mission", "lifetime": "mission",
     "layout": "imposed", "writers": "coder, fixer", "head": "4c1e9a2", "state": "active",
     "files": {
         "milestones/MIL-0008/contract.md": ["# Contract of MIL-0008", "", "| requirement | variant | proof |",
                                             "| greet returns Greetings | any name | tests/greet.rs:12 |",
                                             "| tests updated | 3 tests | cargo test |"],
         "milestones/MIL-0008/notes.md": ["Changed the literal in greet.", "The three tests used Welcome; updated.",
                                          "cargo test: 6 passed."],
         "fixes/merge-1/notes.md": ["Merge round 1: master d83065c into minifactory/MIS-0008.",
                                    "Conflict in src/lib.rs: Yo (MIS-0007) against Greetings (this mission).",
                                    "Asked QST-0002; answer: Keep Greetings.",
                                    "Resolved to this side; checks pass."],
         "findings/greet-tests-repeat-names.md": ["# The greet tests repeat the same three names", "",
                                                  "Not fixed here: outside the touches."],
     },
     "saves": [("4c1e9a2", "SES-0024", "running, last save 0:20 ago"), ("91ab03f", "SES-0023", "at its end"),
               ("2d77e10", "SES-0020", "at its end")]},
    {"id": "DRV-0010", "name": "MIS-0010", "mission": "MIS-0010", "scope": "mission", "lifetime": "mission",
     "layout": "imposed", "writers": "coder, fixer", "head": "b02c5d1", "state": "active",
     "files": {"milestones/MIL-0011/notes.md": ["Word boundaries by Unicode segmentation, hand-written for std only."],
               "milestones/MIL-0013/notes.md": ["14 tests, two of them on Japanese text."]},
     "saves": [("b02c5d1", "SES-0025", "at its end")]},
    {"id": "DRV-0003", "name": "MIS-0003", "mission": "MIS-0003", "scope": "mission", "lifetime": "mission",
     "layout": "imposed", "writers": "coder, fixer", "head": "77aa0e4", "state": "active",
     "files": {"milestones/MIL-0005/notes.md": ["CRLF counted once; a lone CR counts as a line end too."]},
     "saves": [("77aa0e4", "SES-0005", "at its end")]},
    {"id": "DRV-0001", "name": "reviews", "mission": None, "scope": "project", "lifetime": "permanent",
     "layout": "free", "writers": "reviewer", "head": "e3f9c20", "state": "active",
     "files": {"NB-0001.md": ["README has no usage section", "status: fixed"],
               "NB-0002.md": ["Cargo.lock is not committed", "status: open"],
               "NB-0003.md": ["greet's tests repeat the same three names", "status: open"]},
     "saves": [("e3f9c20", "SES-0021", "at its end"), ("0b1d2e3", "SES-0006", "at its end")]},
    {"id": "DRV-0007", "name": "MIS-0007", "mission": "MIS-0007", "scope": "mission", "lifetime": "mission",
     "layout": "imposed", "writers": "coder, fixer", "head": "-", "state": "cleaned", "files": {},
     "saves": [("5aa61b0", "SES-0019", "at its end")]},
]

G["delivery"] = "\uf135" if NERD else ("▲" if not ASCII else "%")
G["initiative"] = "\uf140" if NERD else ("◎" if not ASCII else "O")
G["ticket"] = "\uf02b" if NERD else ("◇" if not ASCII else "t")
G["health"] = "\uf21e" if NERD else ("♡" if not ASCII else "h")
G["cost"] = "\uf155" if NERD else ("$" if not ASCII else "$")
G["production"] = "\uf275" if NERD else ("⚙" if not ASCII else "p")
G["ci"] = "\uf144" if NERD else ("▷" if not ASCII else "C")
for _k, _g, _a, _n in [("passed", "✓", "v", "\uf00c"), ("failed", "✗", "x", "\uf00d"), ("queued", "○", "o", "\uf10c"),
                       ("skipped", "⊘", "-", "\uf05e"), ("cancelled", "✕", "x", "\uf05c"), ("stale", "◌", ".", "\uf017")]:
    G["c_" + _k] = _n if NERD else (_g if not ASCII else _a)
G["bench"] = "\uf24e" if NERD else ("⚖" if not ASCII else "B")
G["arch"] = "\uf1b3" if NERD else ("⊞" if not ASCII else "A")
G["tech"] = "\uf121" if NERD else ("✦" if not ASCII else "T")
for _k, _g, _a in [("asked", "○", "o"), ("researching", "◔", "r"), ("trying", "◑", "s"), ("workshop", "◆", "!"),
                   ("recommended", "◉", "@"), ("decided", "●", "*")]:
    G.setdefault(_k, _g if not ASCII else _a)
# Knowledge is what every role reads before it works: the product, the architecture, the rules,
# answers and notes. Discovery is where the next work is found and thought through, Build is the
# work and its delivery, the Factory is how the factory itself runs and is set. Preferences sit
# apart: they are one person's, not the factory's.
NAV = [("home", G["home"], "Home"), ("inbox", G["needs"], "Inbox"),
       (None, "", ""),
       # what steers the rest: the results aimed at, the choices that trace why, the work to do
       ("initiatives", G["initiative"], "Initiatives"), ("decisions", G["decision"], "Decisions"),
       # tickets feed both sides, product requests and technical debt alike, so they sit above both
       ("tickets", G["ticket"], "Tickets"),
       *[(key, G["dot"], name) for key, _, name in TICKET_PAGES],
       # what is true now: the product and how it is built
       (None, "", "Knowledge"),
       ("map", G["map"], "Product"), ("architecture", G["arch"], "Architecture"),
       # where the next thing is found: the aim, the proposals, the evidence, the thinking, the choices
       (None, "", "Discovery"),
       ("shaping", G["pitch"], "Shaping"),
       ("research", G["note"], "Research"), ("sketches", G["sketch"], "Sketches"), ("bench", G["bench"], "Bench"),
       (None, "", "Build"),
       ("deliveries", G["delivery"], "Deliveries"), ("missions", G["running"], "Missions"),
       ("checks", G["ci"], "Checks"), ("releases", G["release"], "Releases"),
       # the factory itself: how it does, what it costs, what runs underneath, how it is set
       (None, "", "Factory"),
       ("production", G["production"], "Production"), ("health", G["health"], "Health"), ("cost", G["cost"], "Cost"), ("sessions", G["session"], "Sessions"),
       ("drives", G["drive"], "Drives"), ("settings", "\uf013" if NERD else ("◈" if not ASCII else "*"), "Settings"),
       (None, "", ""), ("preferences", "\uf1de" if NERD else ("☰" if not ASCII else "="), "Preferences")]
VIEWS = [n[0] for n in NAV if n[0]]
# The pages of the ticket types show under Tickets only while Tickets or one of them is open.
NOTE_KEYS = {"tickets"} | {key for key, _, _ in TICKET_PAGES}
# the pages used most get a digit, in sidebar order; the rest from the sidebar
DIGITS = dict(zip("1234567890", ["home", "inbox", "initiatives", "tickets", "map", "shaping", "missions", "production",
                                  "health", "cost"]))
ARCH_SECTIONS = ["Components", "Conventions", "Pitfalls", "Libraries", "Tools", "Third parties"]
MAP_SECTIONS = ["Identity", "Glossary", "Features"]
# how fast the factory produces, apart from how healthy it is
PRODUCTION_SECTIONS = ["Overview", "Time"]
HEALTH_SECTIONS = ["Overview", "Mailbox", "Inspections", "Improvements"]

# Boards for the records that move through states, as Linear's: a column per state; a state
# not on the board (dropped, abandoned) shows only in a list view.
SKETCH_COLUMNS = [("active", "Active"), ("in review", "In review"), ("settled", "Settled")]
BENCH_COLUMNS = [("asked", "Asked"), ("researching", "Research"), ("trying", "Try"), ("workshop", "Workshop"),
                 ("recommended", "Recommended"), ("decided", "Decided")]
INITIATIVE_COLUMNS = [("draft", "Draft"), ("planned", "Planned"), ("active", "Active"), ("review", "Review"),
                      ("achieved", "Achieved")]
DELIVERY_COLUMNS = [("draft", "Draft"), ("planned", "Planned"), ("active", "Active"), ("review", "Review"), ("done", "Done")]
RELEASE_COLUMNS = [("planned", "Planned"), ("frozen", "Frozen"), ("candidate", "Candidate"), ("released", "Released")]
TICKET_COLUMNS = [("triage", "Triage"), ("backlog", "Backlog"), ("shaping", "Shaping"), ("planned", "Planned"),
                  ("in progress", "In progress"), ("done", "Done")]
TICKET_KEYS = ["tickets", *[key for key, _, _ in TICKET_PAGES]]
# the field a board reads its column from; every other record calls it state
STATE_FIELD = {"sketches": "status", **{key: "status" for key in TICKET_KEYS}}
MISSION_COLUMNS = [("draft", "Draft"), ("ready", "Ready"), ("running", "In progress"),
                   ("checks", "Checks"), ("review", "In review"), ("human", "Human"), ("done", "Done")]
SESSION_COLUMNS = [("running", "Running"), ("waiting", "Waiting"), ("ended", "Ended"), ("failed", "Failed")]

# ---------------------------------------------------------------- colours and drawing
C = {}
BACKDROP = False


# One word each, all from the forge. Ten steps from dark to hot; the accent is step 6.
THEMES = [
    ("Ember", "the forge: coals to white heat", [52, 88, 124, 160, 166, 202, 208, 214, 220, 229], [1, 1, 1, 1, 3, 3, 3, 3, 3, 7]),
    ("Arc", "the violet of a welding arc", [54, 55, 56, 93, 99, 105, 141, 147, 189, 231], [5, 5, 4, 4, 5, 5, 5, 7, 7, 7]),
    ("Quench", "steel plunged in cold water", [17, 18, 19, 25, 31, 37, 44, 51, 123, 195], [4, 4, 4, 4, 6, 6, 6, 6, 7, 7]),
    ("Patina", "copper left to the weather", [22, 22, 28, 34, 36, 42, 79, 115, 158, 194], [2, 2, 2, 2, 2, 6, 6, 6, 7, 7]),
    ("Temper", "the straw-to-blue colours of tempered steel", [53, 89, 125, 161, 197, 203, 209, 215, 221, 227], [5, 5, 1, 1, 1, 3, 3, 3, 3, 7]),
    ("Iron", "cold metal, no colour", [235, 237, 239, 241, 243, 245, 247, 250, 253, 255], [0, 0, 7, 7, 7, 7, 7, 7, 7, 7]),
]
SETTINGS = {"theme": 0, "motion": True, "backdrop": True}
# Who acts at each gate of this project (DEC-0010 keeps one actor a gate; the policy names it):
# human waits for you, veto passes after a delay unless you stop it, auto passes at once.
MODELS = ["opus", "sonnet", "haiku"]
AGENTS = [("author", "opus", "high"), ("coder", "sonnet", "medium"), ("reviewer", "opus", "high"),
          ("fixer", "sonnet", "high"), ("product", "opus", "high"), ("bench", "opus", "high"),
          ("steward", "sonnet", "low"), ("inspection", "opus", "medium")]
FLOW = [("Fix rounds before the human", "3"), ("Merge method", "squash"), ("Gating workflow", ".github/workflows/ci.yml"),
        ("Pull request label", "minifactory"), ("Sessions at once", "4"), ("Steward runs", "every 5 missions"),
        ("Inspection runs", "every 50 missions"), ("Monthly budget", "$300, warn at 80%")]
GATE_POLICIES = ["human", "veto 2h", "auto"]
# accepting a decision, cutting a release and accepting a risk stay human whatever the settings (DEC-0074)
FIXED_GATES = {"Accept a decision (a bet, a plan)", "Cut a release", "Accept a risk"}
GATES = [["Start a delivery", "human"], ["Accept a decision (a bet, a plan)", "human"], ["Accept a risk", "human"],
         ["Validate a mission", "veto 2h"], ["Merge a pull request on a valid review", "auto"], ["Triage a ticket", "auto"], ["Human gate before the merge", "human"],
         ["Freeze a release", "auto"], ["Cut a release", "human"], ["Start an improvement trial", "veto 2h"]]
PAIRNO = {}
RICH = [True]


def apply_theme(i):
    """Recolour the accent, its pill, the ten-step gradient and the activity ramp, live."""
    SETTINGS["theme"] = i
    _, _, rich_cols, basic = THEMES[i]
    cols = rich_cols if RICH[0] else basic
    for k in range(10):
        curses.init_pair(PAIRNO[f"g{k}"], cols[k], -1)
    curses.init_pair(PAIRNO["accent"], cols[6], -1)
    curses.init_pair(PAIRNO["p_accent"], cols[6], 236 if RICH[0] else -1)
    # four steps of the theme's own gradient, from its darkest up to the accent, as GitHub's greens
    for k, step in enumerate((0, 2, 4, 6), start=1):
        curses.init_pair(PAIRNO[f"h{k}"], cols[step], -1)


def heat(level):
    """The theme's gradient at `level` (0..1), bold at the hot end."""
    k = max(0, min(9, int(level * 10)))
    return C[f"g{k}"] | (curses.A_BOLD if k >= 8 else 0)


def init_colours():
    curses.start_color()
    curses.use_default_colors()
    rich = curses.COLORS >= 256
    pairs = {
        "fg": (-1, -1), "dim": (245 if rich else curses.COLOR_WHITE, -1),
        "faint": (239 if rich else curses.COLOR_BLACK, -1),
        "accent": (105 if rich else curses.COLOR_BLUE, -1),
        "yellow": (214 if rich else curses.COLOR_YELLOW, -1),
        "green": (78 if rich else curses.COLOR_GREEN, -1),
        "red": (203 if rich else curses.COLOR_RED, -1),
        "violet": (141 if rich else curses.COLOR_MAGENTA, -1),
        "orange": (209 if rich else curses.COLOR_RED, -1),
        "sel": (255 if rich else curses.COLOR_WHITE, 237 if rich else curses.COLOR_BLUE),
        "nav": (252 if rich else curses.COLOR_WHITE, 235 if rich else -1),
    }
    # the activity grid's levels, from an empty day to the busiest, as GitHub's contribution graph
    # the activity grid: an empty day in dark grey, then four steps set by the theme
    for k in range(5):
        pairs[f"h{k}"] = (236 if rich else curses.COLOR_BLACK, -1)
    pill_bg = 236 if rich else -1
    pairs["cap"] = (pill_bg if rich else -1, -1)
    for name in ("fg", "dim", "faint", "accent", "yellow", "green", "red", "violet", "orange"):
        pairs["p_" + name] = (pairs[name][0], pill_bg)
    for k in range(10):
        pairs[f"g{k}"] = (-1, -1)
    RICH[0] = rich
    for i, (name, (fg, bg)) in enumerate(pairs.items(), start=1):
        curses.init_pair(i, fg, bg)
        C[name] = curses.color_pair(i)
        PAIRNO[name] = i
    apply_theme(SETTINGS["theme"])


def put(win, y, x, text, attr=0, width=None):
    if BACKDROP:
        attr = C["faint"]
    h, w = win.getmaxyx()
    if y < 0 or y >= h or x < 0 or x >= w:
        return
    if width is not None:
        text = text[:max(0, width)]
    text = text[:max(0, w - x - (1 if y == h - 1 else 0))]
    try:
        win.addstr(y, x, text, attr)
    except curses.error:
        pass


def clip(text, n):
    return text if len(text) <= n else text[:max(0, n - 1)] + "…"


def frame(win, style, title=None):
    if BACKDROP:
        style = C["faint"]
    h, w = win.getmaxyx()
    put(win, 0, 0, G["tl"] + G["h"] * (w - 2) + G["tr"], style)
    if title:
        put(win, 0, 2, f" {title} ", C["dim"])
    for y in range(1, h - 1):
        put(win, y, 0, G["v"], style)
        put(win, y, w - 1, G["v"], style)
    try:
        win.addstr(h - 1, 0, G["bl"] + G["h"] * (w - 2), style)
        win.insstr(h - 1, w - 1, G["br"], style)
    except curses.error:
        pass


def rule(win, y, style):
    """A separator across a framed window, joined to its borders."""
    h, w = win.getmaxyx()
    put(win, y, 0, G["lt"] + G["h"] * (w - 2) + G["rt"], style)


def box(win, y, x, h, w, style, title=None):
    # A card that does not fit is cut to what is left; one with no room is drawn nowhere.
    H, W = win.getmaxyx()
    h, w = min(h, H - y), min(w, W - x)
    if h < 3 or w < 6 or y < 0 or x < 0:
        return curses.newwin(1, 1, 0, 0)
    sub = win.derwin(h, w, y, x)
    sub.erase()  # a card hides what is behind it, the dither included
    frame(sub, style, title)
    return sub


def elapsed(start):
    s = int(time.time() - start)
    return f"{s // 60}:{s % 60:02d}"


def bars(diff):
    n = {"low": 1, "medium": 2, "high": 3}[diff]
    return G["on"] * n + G["off"] * (3 - n)


def mmark(m):
    if m.get("held"):
        return G["held"], "orange"
    return G[m["state"]], {"draft": "dim", "ready": "dim", "running": "yellow", "checks": "accent", "review": "violet",
                           "human": "accent", "done": "green"}[m["state"]]


def smark(s):
    # a live session spins
    spin = SPINNER[int(time.time() * 10) % len(SPINNER)] if not ASCII else G["running"]
    return {"running": (spin, "yellow"), "waiting": (G["wait"], "accent"),
            "ended": (G["check"], "green"), "failed": (G["fail"], "red")}[s["state"]]


def sdur(s):
    return elapsed(s["start"]) if s["state"] == "running" else s["dur"]


def cmark(state):
    """The glyph of a check run or job; a running one spins."""
    if state == "running":
        return (SPINNER[int(time.time() * 10) % len(SPINNER)] if not ASCII else G["running"]), "yellow"
    return G["c_" + state], CHECK_STYLE[state]


def rdur(r):
    return elapsed(r["start"]) if r["state"] == "running" else r["dur"]


def mission(mid):
    return next(m for m in MISSIONS if m["id"] == mid)


def sessions_of(mid):
    return [s for s in SESSIONS if s["mission"] == mid]


def live_of(mid):
    return next((s for s in SESSIONS if s["mission"] == mid and s["state"] == "running"), None)


def inbox():
    items = []
    for qid, (mid, text, _) in QUESTIONS.items():
        items.append(("question", qid, text, mid, mission(mid)))
    for q in QUESTION_LIST:
        if q["state"] == "open" and q["id"] not in QUESTIONS:
            items.append(("question", q["id"], q["title"], f"routed to you: {q['route'][0][1]}", q))
    for o in INITIATIVES:
        if o["state"] == "review":
            items.append(("initiative", o["id"], o["title"], "review: is the target reached?", o))
    for dl in DELIVERIES:
        if dl["state"] == "draft" and not plan_of(dl["id"]):
            items.append(("delivery", dl["id"], dl["title"], f"draft from the {dl['origin'][0]}: propose its plan", dl))
        elif dl["state"] == "review":
            items.append(("delivery", dl["id"], dl["title"], "review: is its goal met?", dl))
    triage = [t for t in TICKETS if t["status"] == "triage" and t["type"] != "QST"]  # questions are listed above
    for t in triage:
        items.append(("ticket", t["id"], t["title"], "to triage", t))
    for d in DECISIONS:
        if d["state"] == "proposed":
            items.append(("decision", d["id"], d["title"],
                          f"{d['kind']} decision, size {d['size'][0]}: accept applies its delta", d))
    for m in MISSIONS:
        if m["state"] == "draft":
            items.append(("mission", m["id"], m["title"], "draft to validate", m))
        if m.get("held"):
            items.append(("mission", m["id"], m["title"], "held: " + m["held"], m))
        if m["state"] == "human":
            items.append(("mission", m["id"], m["title"], f"{m['gate']} waits on you", m))
    for pt in PITCHES:
        if pt["state"] == "shaped":
            items.append(("pitch", pt["id"], pt["title"], "shaped: bet or drop", pt))
    for r in RELEASES:
        if r["state"] == "candidate":
            items.append(("release", r["id"], f"Release {r['id']}", "candidate to cut", r))
    for o in OPTIMIZATIONS:
        if o["state"] == "proposed":
            items.append(("optimization", o["id"], o["title"], "proposal: trial or dismiss", o))
    for x in SKETCHES:
        if x["status"] == "in review":
            items.append(("sketch", x["id"], x["title"], "choose a variant", x))
    for b in BENCHES:
        if b["state"] == "recommended":
            items.append(("bench", b["id"], b["title"], "recommended: choose", b))
        if b["waiting"]:
            items.append(("bench", b["id"], b["title"], f"workshop, round {len(b['workshop']) + 1}: your turn", b))
    # a failed run that went back to a coder needs nobody (DEC-0064); one that did not waits on the human
    for r in CHECK_RUNS:
        if r["state"] == "failed" and not r.get("sent"):
            items.append(("checkrun", r["id"], f"ci on PR #{r['pr']}", "failed, not sent back: rerun or look", r))
    return items


def counts():
    running = sum(1 for m in MISSIONS if m["state"] in ("running", "checks", "review") and not m.get("held"))
    queued = sum(1 for m in MISSIONS if m["state"] == "ready")
    done = sum(1 for m in MISSIONS if m["state"] == "done")
    return running, len({i[1] if i[0] != "question" else i[3] for i in inbox()}), queued, done


# ---------------------------------------------------------------- property card
def properties(win, y, x, w, rows, title="Properties"):
    """Rows (glyph, glyph style, text, text style), the text column aligned for every row."""
    gw = max(len(g) for g, _, _, _ in rows) + 2
    card = box(win, y, x, len(rows) + 4, w, C["faint"], title)
    for i, (glyph, gs, text, ts) in enumerate(rows):
        put(card, 2 + i, 2, glyph, C[gs])
        put(card, 2 + i, 2 + gw, clip(text, w - gw - 5), C[ts])
    return len(rows) + 4


def tabs(win, y, x, names, current):
    for i, name in enumerate(names):
        on = i == current
        put(win, y, x, f" {name} ", (C["sel"] | curses.A_BOLD) if on else C["dim"])
        x += len(name) + 3
    put(win, y, x + 1, "tab ⇧tab", C["faint"])


def keys_line(win, y, x, keys):
    for k, word in keys:
        put(win, y, x, k, C["fg"])
        put(win, y, x + len(k) + 1, word, C["dim"])
        x += len(k) + len(word) + 4


# ---------------------------------------------------------------- the app
class App:
    def __init__(self, scr):
        self.scr = scr
        self.view = "home"
        self.focus = "content"
        self.nav = 0
        self.layout = {k: "board" for k in ("missions", "sessions", "shaping", "sketches", "bench", "initiatives",
                                            "deliveries", "releases", *TICKET_KEYS)}
        self.col = {"missions": 2, "sessions": 0, "shaping": 2, "sketches": 1, "bench": 3, "initiatives": 2,
                    "deliveries": 1, "releases": 0, **{key: 1 for key in TICKET_KEYS}}
        self.map_sec = MAP_SECTIONS.index("Features")  # the Product opens on its features
        self.sig_sec = 0
        self.prod_sec = 0
        self.arch_sec = 0
        self.row = {}
        self.views = {page: [{"name": n, "filter": f, "custom": False} for n, f in vs]
                      for page, vs in DEFAULT_VIEWS.items()}
        self.cur = {page: 0 for page in DEFAULT_VIEWS}
        self.editor = None
        self.picker = None
        self.stack = []  # open tickets: dicts with kind, obj, tab, sel, scroll
        self.input = None
        self.toast = None
        self.help = False

    # ------------------------------------------------------------ sidebar
    def sidebar(self, h, w):
        # wider on a wide terminal, as Linear's sidebar
        nw = 22 if w < 140 else 28 if w < 190 else 32
        # one blank row above, as above the shell, so neither touches the top of the terminal
        win = self.scr.derwin(h - 1, nw, 1, 0)
        # the list changes length as Tickets opens and closes: a row left from the last frame
        # would show through
        win.erase()
        put(win, 1, 2, "▟" if not ASCII else "#", C["accent"] | curses.A_BOLD)
        put(win, 1, 4, "Minifactory", C["fg"] | curses.A_BOLD)
        # the project selector; its chevron shows when it has the focus, as on hover
        hl = self.focus == "nav" and self.nav == -1
        py = 3  # one blank row under the name
        if hl:
            put(win, py, 1, " " * (nw - 2), C["sel"])
        put(win, py, 2, G["drive"] if not NERD else "\uf07b", C["sel"] if hl else C["faint"])
        put(win, py, 4, clip(PROJECT, nw - 9), C["sel"] if hl else C["dim"])
        if hl:
            put(win, py, nw - 3, "\uf078" if NERD else ("⌄" if not ASCII else "v"), C["sel"])
        y = 5
        running, needs, queued, _ = counts()
        open_t = [t for t in TICKETS if t["status"] not in ("done", "won't do")]
        badge = {"inbox": needs, "research": sum(1 for x in RESEARCH if x["state"] == "stale"),
                 "deliveries": sum(1 for d in DELIVERIES if d["state"] in ("draft", "review")),
                 "missions": len(MISSIONS), "sessions": len(SESSIONS), "drives": len(DRIVES),
                 "decisions": sum(1 for d in DECISIONS if d["state"] == "proposed"),
                 "tickets": len(open_t),
                 **{key: sum(1 for t in open_t if t["type"] == tt) for key, tt, _ in TICKET_PAGES},
                 "initiatives": sum(1 for o in INITIATIVES if o["state"] in ("active", "review")),
                 "checks": sum(1 for r in CHECK_RUNS if r["state"] in ("running", "failed")),
                 "map": len(FEATURES), "shaping": sum(1 for pt in PITCHES if pt["state"] != "dropped"),
                 "releases": sum(1 for r in RELEASES if r["state"] != "released"),
                 "health": sum(1 for o in OPTIMIZATIONS if o["state"] in ("proposed", "trial")),
                 "sketches": sum(1 for x in SKETCHES if x["status"] != "archived"),
                 "architecture": len(COMPONENTS) + len(CONVENTIONS) + len(PITFALLS) + len(TECH) + len(TOOLS) + len(THIRD_PARTIES),
                 "bench": sum(1 for b in BENCHES if b["state"] not in ("decided", "dropped"))}
        # a short terminal drops the blank row above each section's name, then the counts at the bottom
        tight, bare = h < 34, h < 25
        if bare:  # below 25 rows the sections lose their names, so every page still fits
            y = 4
        lines = []
        for key, glyph, name in NAV:
            if key is None and bare:
                continue
            if key is None and not name:  # a gap with no title is one blank row
                lines.append(None)
            elif key is None:
                if not tight:
                    lines.append(None)
                lines.append(("", "", name))
            elif key in NOTE_PAGE_TYPE and not self.notes_open():
                continue
            else:
                lines.append((key, glyph, name))
        if len(lines) > h - 1 - y:  # the blank rows go first when the list does not fit
            lines = [ln for ln in lines if ln is not None]
        # a page past the bottom scrolls the list, as the notes' pages can push it there
        cur = self.view if self.focus != "nav" or self.nav < 0 else VIEWS[self.nav]
        room = h - 1 - y
        at = next((i for i, ln in enumerate(lines) if ln and ln[0] == cur), 0)
        shift = max(0, at - room + 2) if len(lines) > room else 0
        for ln in lines[shift:shift + room]:
            if ln is None:
                y += 1
                continue
            key, glyph, name = ln
            if not key:
                put(win, y, 2, name, C["faint"])
                y += 1
                continue
            child = key in NOTE_PAGE_TYPE
            on = key == self.view
            hl = self.focus == "nav" and self.nav >= 0 and VIEWS[self.nav] == key
            attr = C["sel"] if hl else (C["fg"] | curses.A_BOLD if on else C["dim"])
            if hl:
                put(win, y, 1, " " * (nw - 2), C["sel"])
            gs = C["accent"] if key == "inbox" and needs else attr
            if child:
                gs = C["sel"] if hl else C[TICKET_TYPES[NOTE_PAGE_TYPE[key]][1]]
            put(win, y, 4 if child else 2, glyph, gs if not hl else C["sel"])
            put(win, y, 6 if child else 4, clip(name, nw - 12) if child else name, attr)
            n = badge.get(key)
            if n:
                put(win, y, nw - 2 - len(str(n)), str(n), C["accent"] if key == "inbox" else C["faint"])
            y += 1
        if y < h - 3:
            put(win, h - 3, 2, f"{G['running']} {running} running", C["yellow"])
            put(win, h - 2, 2, f"{G['ready']} {queued} queued", C["dim"])
        return nw

    # ------------------------------------------------------------ content views
    def content(self, win):
        if self.view in NOTE_PAGE_TYPE:
            self.view_tickets(win, self.view, next(name for key, _, name in TICKET_PAGES if key == self.view))
            return
        getattr(self, "view_" + self.view)(win)

    def topbar(self, win, title, extra=None):
        """The title on the left; the display settings on the right, as Linear's title bar."""
        h, w = win.getmaxyx()
        put(win, 0, 2, title, C["fg"] | curses.A_BOLD)
        parts = []  # (text, style), left to right
        if extra:
            for name, on in extra:
                parts.append((f" {name} ", (C["sel"] | curses.A_BOLD) if on else C["dim"]))
            parts.append((" t", C["faint"]))
        x = w - 2 - sum(len(t) for t, _ in parts)
        for text, style in parts:
            put(win, 0, x, text, style)
            x += len(text)

    # ------------------------------------------------------------ the signature: a dithered forge
    NOISE = None
    FLAT = None

    def noise(self, x, y):
        """Smooth value noise on a wrapping 64x64 lattice."""
        if App.NOISE is None:
            import random
            rnd = random.Random(7)
            App.NOISE = [[rnd.random() for _ in range(64)] for _ in range(64)]
        n = App.NOISE
        fx, fy = math.floor(x), math.floor(y)
        xi, yi = fx & 63, fy & 63
        xf, yf = x - fx, y - fy
        u, v = xf * xf * (3 - 2 * xf), yf * yf * (3 - 2 * yf)
        a, b = n[yi][xi], n[yi][(xi + 1) & 63]
        c, d = n[(yi + 1) & 63][xi], n[(yi + 1) & 63][(xi + 1) & 63]
        return (a + (b - a) * u) + ((c + (d - c) * u) - (a + (b - a) * u)) * v

    def fbm(self, x, y):
        return (self.noise(x, y) * 0.55 + self.noise(x * 2.1 + 17, y * 2.1 + 9) * 0.3
                + self.noise(x * 4.3 + 31, y * 4.3 + 5) * 0.15)

    def dither(self, win):
        """The forge of the logo generator, unchanged: heat pouring from the top, hottest in
        the two upper corners, its flow turning slowly, drawn with an ordered (Bayer) dither
        in the theme's gradient. The only animation of the home page."""
        h, w = win.getmaxyx()
        t = time.time() if SETTINGS["motion"] else 1000.0
        ramp = "█▓▒░·" if not ASCII else "#%+:."
        fx = math.sin(t * 0.11) * 1.8 + math.sin(t * 0.037) * 3.0
        fy = t * 0.22 + math.cos(t * 0.093) * 1.5
        depth = h * 0.62       # the pour from the top
        # The same field as before, computed faster so it can be drawn more often: the
        # lattice flattened, the noise inlined, and what depends only on x or y hoisted.
        if App.NOISE is None:
            self.noise(0.0, 0.0)
        flat = App.FLAT or [v for row in App.NOISE for v in row]
        App.FLAT = flat
        floor = math.floor

        def nz(x, y):
            ix, iy = floor(x), floor(y)
            xf, yf = x - ix, y - iy
            xi, yi = ix & 63, (iy & 63) << 6
            xj, yj = (xi + 1) & 63, (yi + 64) & 4095
            u, v = xf * xf * (3 - 2 * xf), yf * yf * (3 - 2 * yf)
            a, b, c, d = flat[yi + xi], flat[yi + xj], flat[yj + xi], flat[yj + xj]
            top = a + (b - a) * u
            return top + ((c + (d - c) * u) - top) * v

        def fbm(x, y):
            return nz(x, y) * 0.55 + nz(x * 2.1 + 17, y * 2.1 + 9) * 0.3 + nz(x * 4.3 + 31, y * 4.3 + 5) * 0.15

        corners = [0.5 + 0.8 * (1 - min(x, w - 1 - x) / (w / 2)) ** 2 for x in range(w)]
        bayer = [[(b + 0.5) / 16 * 0.6 for b in row] for row in ([0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5])]
        faint = C["faint"]
        ax, bx = fx * 0.5, fy * 0.4
        for y in range(h):
            fall = math.exp(-((y / depth) ** 1.5) * 3.0)
            th = bayer[y & 3]
            wy, ny = y * 0.08 - bx, y * 0.12 - fy
            # the warp is low-frequency: sampled every other column and interpolated, it
            # looks the same and costs half
            warp = [fbm(x * 0.04 + ax, wy) * 3.2 for x in range(0, w + 2, 2)]
            for x in range(w):
                k = x >> 1
                wx = warp[k] if not x & 1 else (warp[k] + warp[k + 1]) * 0.5
                n = fbm(x * 0.055 + wx + fx, ny + wx * 0.5)
                # the same flow everywhere: strong at the top and a faint haze below, so the
                # whole page belongs to one forge
                level = fall * corners[x] * (0.3 + 1.15 * n) - 0.17
                haze = 0.2 * n * n - 0.06
                if haze > level:
                    level = haze
                if level <= 0 or level < th[x & 3]:
                    continue
                i = 0 if level > 0.92 else 1 if level > 0.72 else 2 if level > 0.5 else 3 if level > 0.3 else 4
                put(win, y, x, ramp[i], heat(level * 0.55) if i < 4 else faint)

    def view_home(self, win):
        """Centred: the name, one line of counts, what needs you, then what runs."""
        h, w = win.getmaxyx()
        if SETTINGS["backdrop"]:
            self.dither(win)
        cw = min(72, w - 8)
        cx = (w - cw) // 2
        items = inbox()
        live = [s for s in SESSIONS if s["state"] == "running"]
        block = 5 + 2 + 2 + (len(items) + 4) + 1 + (len(live) + 4)
        compact = block + 2 > h
        if compact:
            block -= 4
        y = max(1, (h - block) // 2)
        if not ASCII and not compact and w >= 110:
            lines = geo_banner()
        elif not ASCII and not compact:
            lines = [" ".join(BANNER[ch][r] for ch in "MINIFACTORY") for r in range(3)]
        else:
            lines = ["M I N I F A C T O R Y"]
        def centred(y, text, attr):
            # two blank cells each side keep the dither off the text
            x = (w - len(text)) // 2
            put(win, y, x - 2, " " * (len(text) + 4), 0)
            put(win, y, x, text, attr)

        # the name in the theme's gradient, with a band of heat sweeping across it
        t = time.time() if SETTINGS["motion"] else 0.0
        for r, line in enumerate(lines):
            x0 = (w - len(line)) // 2
            put(win, y + r, x0 - 2, " " * (len(line) + 4), 0)
            for i, ch in enumerate(line):
                if ch == " ":
                    continue
                band = math.exp(-((i / max(1, len(line)) - ((t * 0.3) % 1.5 - 0.25)) * 6) ** 2)
                level = 0.62 - r / max(1, len(lines)) * 0.22 + band * 0.45
                put(win, y + r, x0 + i, ch, heat(level))
        y += len(lines) + 1
        if not compact:
            centred(y, "software built by agents, decided by you", C["dim"])
            y += 2
        running, needs, queued, done = counts()
        stats = [(f"{G['needs']} {needs} need you", "accent"), (f"{G['running']} {running} running", "yellow"),
                 (f"{G['ready']} {queued} queued", "dim"), (f"{G['done']} {done} done", "green")]
        total = sum(len(t) for t, _ in stats) + 4 * (len(stats) - 1)
        x = (w - total) // 2
        put(win, y, x - 2, " " * (total + 4), 0)
        for t, st in stats:
            put(win, y, x, t, C[st])
            x += len(t) + 4
        y += 2
        sel = self.row.get("home", 0)
        card = box(win, y, cx, len(items) + 4, cw, C["accent"] if self.focus == "content" else C["faint"], "Needs you")
        for i, (kind, iid, text, sub, _) in enumerate(items):
            on = i == sel and self.focus == "content"
            if on:
                put(card, 2 + i, 1, " " * (cw - 2), C["sel"])
            put(card, 2 + i, 2, G["needs"], C["accent"] if not on else C["sel"])
            put(card, 2 + i, 4, iid, C["dim"] if not on else C["sel"])
            put(card, 2 + i, 14, clip(text, cw - 32), C["fg"] if not on else C["sel"])
            put(card, 2 + i, cw - 2 - min(16, len(sub)), clip(sub, 16), C["faint"] if not on else C["sel"])
        y += len(items) + 5
        card2 = box(win, y, cx, len(live) + 4, cw, C["faint"], "Running now")
        for i, s in enumerate(live):
            g, gs = smark(s)
            put(card2, 2 + i, 2, g, C[gs])
            put(card2, 2 + i, 4, s["mission"], C["dim"])
            put(card2, 2 + i, 14, clip(f"{s['role']} {G['dot']} {mission(s['mission'])['title']}", cw - 32), C["fg"])
            put(card2, 2 + i, cw - 18, s["id"], C["faint"])
            put(card2, 2 + i, cw - 8, f"{sdur(s):>5}", C["faint"])

    def view_inbox(self, win):
        self.topbar(win, "Inbox")
        items = inbox()
        h, w = win.getmaxyx()
        sel = self.row.get("inbox", 0)
        for i, (kind, iid, text, sub, _) in enumerate(items):
            y = 3 + i * 2
            on = i == sel and self.focus == "content"
            if on:
                put(win, y, 1, " " * (w - 2), C["sel"])
            put(win, y, 2, G["needs"], C["accent"])
            put(win, y, 4, iid, C["dim"] if not on else C["sel"])
            put(win, y, 14, clip(text, w - 40), (C["fg"] | curses.A_BOLD) if not on else C["sel"])
            put(win, y + 1, 14, clip(f"{kind} {G['dot']} {sub}", w - 20), C["faint"])

    def board(self, win, kind, columns, items, card_fn, card_h):
        h, w = win.getmaxyx()
        cw = (w - 2) // len(columns)
        col = self.col[kind]
        for ci, (key, name) in enumerate(columns):
            x = 1 + ci * cw
            its = [i for i in items if i[STATE_FIELD.get(kind, "state")] == key]
            focus = ci == col and self.focus == "content"
            if kind == "sessions":
                g = {"running": G["running"], "waiting": G["wait"], "ended": G["check"], "failed": G["fail"]}[key]
            elif kind == "deliveries":
                g = DELIVERY_STYLE[key][0]
            elif kind in TICKET_KEYS:
                g = TICKET_GLYPH[key]
            elif kind == "initiatives":
                g = INITIATIVE_GLYPH[key]
            else:
                g = G.get(key, G["dot"])
            put(win, 5, x + 1, f"{g} {name}", (C["fg"] | curses.A_BOLD) if focus else C["dim"])
            put(win, 5, x + len(name) + 4, str(len(its)), C["faint"])
            y = 7
            sel = self.row.get((kind, ci), 0)
            for ri, it in enumerate(its):
                if y + card_h >= h:
                    put(win, y, x + 2, f"+{len(its) - ri} more", C["faint"])
                    break
                on = focus and ri == min(sel, len(its) - 1)
                card = box(win, y, x, card_h, cw - 1, C["accent"] if on else C["faint"])
                card_fn(card, it, cw - 5, on)
                y += card_h

    @staticmethod
    def corner(card, text, style):
        """A short fact in the card's top right corner."""
        h, w = card.getmaxyx()
        put(card, 1, w - 2 - len(text), text, style)

    def mission_card(self, card, m, iw, on):
        """Only what the column does not already say: the column is the state."""
        g, gs = mmark(m)
        put(card, 1, 2, m["id"], C["dim"])
        if m.get("needs"):
            put(card, 1, 11, G["needs"], C["accent"])
        live = live_of(m["id"])
        # top right: how long the live session has run, the merge commit, or the age
        if live:
            self.corner(card, elapsed(live["start"]), C["yellow"])
        elif m["state"] == "done":
            self.corner(card, m["hash"], C["faint"])
        else:
            self.corner(card, m["age"], C["faint"])
        put(card, 2, 2, g, C[gs])
        put(card, 2, 4, clip(m["title"], iw - 2), C["fg"] | (curses.A_BOLD if on else 0))
        if m.get("held"):
            line, st = "held: " + m["held"], "orange"
        elif m.get("needs", "").startswith("QST"):
            line, st = f"{m['needs']} waits on you", "accent"
        elif live:
            line, st = f"{live['role']} {live['id']}" + (f" {G['dot']} {m['round']}" if m.get("round") else ""), "dim"
        elif m["state"] == "draft":
            line, st = "to validate", "accent"
        elif m["state"] == "human":
            line, st = f"{m['gate']} waits on you", "accent"
        elif m["state"] == "ready":
            line, st = m.get("note", ""), "dim"
        elif m["state"] == "checks":
            run = checks_of(m["id"])[0]
            line, st = f"PR #{run['pr']} {G['dot']} run {run['id']} {run['state']}", "dim"
        else:
            line, st = f"merged {m['age']} ago", "faint"
        put(card, 3, 2, clip(line, iw), C[st])
        done = sum(1 for _, d, _ in m["milestones"] if d)
        foot = f"{bars(m['diff'])} {m['diff']}"
        if m["state"] != "done":
            foot += f" {G['dot']} {done}/{len(m['milestones'])}"
        if m.get("outcome"):
            foot += f" {G['outcome']}"
        put(card, 4, 2, foot, C["faint"])

    def session_card(self, card, s, iw, on):
        """The column says running, waiting, ended or failed; the card says the rest."""
        g, gs = smark(s)
        put(card, 1, 2, s["id"], C["dim"])
        self.corner(card, sdur(s), C["yellow"] if s["state"] == "running" else C["faint"])
        put(card, 2, 2, g, C[gs])
        put(card, 2, 4, clip(f"{s['role']} {G['dot']} {s['mission']}", iw - 2), C["fg"] | (curses.A_BOLD if on else 0))
        # the third line only when it adds something: what it waits on, why it failed,
        # an exit that was not 0; otherwise the mission's title, for context
        if s["state"] == "waiting":
            line, st = s["how"].replace("waiting ", ""), "accent"
        elif s["state"] == "failed":
            line, st = s["how"], "red"
        elif s["state"] == "ended" and s["how"] != "exited 0":
            line, st = s["how"], "orange"
        else:
            line, st = mission(s["mission"])["title"], "dim"
        put(card, 3, 2, clip(line, iw), C[st])
        put(card, 4, 2, clip(f"{G['model']} {s['model']} {G['dot']} {s['host']}", iw), C["faint"])

    def list_rows(self, win, kind, rows, top=3):
        """Linear-style rows: id, state glyph, title, then pills and a date flush right.

        A row is (glyph, glyph style, id, title, pills, right); a pill is (dot, dot style, text).
        """
        h, w = win.getmaxyx()
        sel = self.row.get(kind, 0)
        y = top
        for i, (glyph, gs, iid, title, pills, right) in enumerate(rows):
            if y >= h - 1:
                put(win, y - 1, 4, f"+{len(rows) - i} more", C["faint"])
                break
            on = i == sel and self.focus == "content"
            if on:
                put(win, y, 1, " " * (w - 2), C["sel"])
            put(win, y, 2, G["dot"] * 3 if not ASCII else "...", C["faint"] if not on else C["sel"])
            put(win, y, 6, iid, C["dim"] if not on else C["sel"])
            put(win, y, 16, glyph, C[gs] if not on else C["sel"])
            # pills from the right edge leftwards, then the title gets what is left
            x = w - 2 - len(right)
            put(win, y, x, right, C["faint"] if not on else C["sel"])
            x -= 2
            for dot, ds, text in reversed(pills):
                caps = len(G["cap_l"]) + len(G["cap_r"])
                width = len(dot) + len(text) + 3 + caps
                if x - width < 18 + 20:
                    break
                x -= width
                if caps:
                    put(win, y, x, G["cap_l"], C["cap"])
                    put(win, y, x + width - 1, G["cap_r"], C["cap"])
                inner = x + len(G["cap_l"])
                put(win, y, inner, " " * (width - caps), C["p_dim"])
                put(win, y, inner + 1, dot, C["p_" + ds])
                put(win, y, inner + 2 + len(dot), text, C["p_dim"])
                x -= 1
            put(win, y, 18, clip(title, x - 20), C["fg"] if not on else (C["sel"] | curses.A_BOLD))
            y += 1

    # ------------------------------------------------------------ saved views
    @staticmethod
    def field(item, name):
        if name == "_needs":
            return bool(item.get("needs") or item.get("held"))
        return item.get(name)

    def base(self, page):
        return {"deliveries": DELIVERIES, "missions": self.ordered_missions(), "sessions": SESSIONS, "decisions": DECISIONS,
                "drives": DRIVES, "research": RESEARCH, "shaping": PITCHES,
                "releases": RELEASES, "sketches": SKETCHES, "bench": BENCHES, "tickets": TICKETS,
                "initiatives": INITIATIVES,
                **{key: [t for t in TICKETS if t["type"] == tt] for key, tt, _ in TICKET_PAGES}}[page]

    def notes_open(self):
        cur = VIEWS[self.nav] if self.focus == "nav" and self.nav >= 0 else self.view
        return cur in NOTE_KEYS

    def items(self, page, view=None):
        f = self.views[page][self.cur[page] if view is None else view]["filter"]
        return [i for i in self.base(page) if all(not vals or self.field(i, k) in vals for k, vals in f.items())]

    def view_tabs(self, win, page):
        """The page's saved views as tabs, each with its count, like Linear's."""
        h, w = win.getmaxyx()
        x = 2
        for i, v in enumerate(self.views[page]):
            on = i == self.cur[page]
            label = f" {v['name']} {len(self.items(page, i))} "
            if x + len(label) > w - 42:
                put(win, 3, x, "…", C["faint"])
                break
            put(win, 3, x, label, (C["sel"] | curses.A_BOLD) if on else (C["dim"] if not v["custom"] else C["accent"]))
            x += len(label) + 1
        hint = "tab view   n new   e edit   d delete"
        put(win, 3, w - 2 - len(hint), hint, C["faint"])

    def mission_list(self):
        return self.items("missions")

    def session_list(self):
        return self.items("sessions")

    def mission_pills(self, m):
        pills = []
        if m.get("needs"):
            pills.append((G["needs"], "accent", m["needs"] if m["needs"].startswith("QST") else "needs you"))
        if m.get("held"):
            pills.append((G["held"], "orange", "held"))
        if m.get("round"):
            pills.append((G["dot"], "violet", m["round"]))
        pills.append((bars(m["diff"]), "dim", m["diff"]))
        pills.append((G["decision"], "accent", "DEC-0001"))
        pills.append((G["model"], "violet", m.get("model", "sonnet")))
        return pills

    def ordered_missions(self):
        order = {k: i for i, (k, _) in enumerate(MISSION_COLUMNS)}
        return sorted(MISSIONS, key=lambda m: (order[m["state"]], m["id"]))

    def view_missions(self, win):
        lay = self.layout["missions"]
        self.topbar(win, "Missions", [("Board", lay == "board"), ("List", lay == "list")])
        self.view_tabs(win, "missions")
        if lay == "board":
            self.board(win, "missions", MISSION_COLUMNS, self.items("missions"), self.mission_card, 6)
        else:
            rows = []
            for m in self.mission_list():
                g, gs = mmark(m)
                live = live_of(m["id"])
                right = m.get("hash") or (elapsed(live["start"]) if live else m["age"])
                rows.append((g, gs, m["id"], m["title"], self.mission_pills(m), f"{right:>7}"))
            self.list_rows(win, "missions", rows, top=5)

    def view_sessions(self, win):
        lay = self.layout["sessions"]
        self.topbar(win, "Sessions", [("Board", lay == "board"), ("List", lay == "list")])
        self.view_tabs(win, "sessions")
        if lay == "board":
            self.board(win, "sessions", SESSION_COLUMNS, self.items("sessions"), self.session_card, 6)
        else:
            rows = []
            for s in self.session_list():
                g, gs = smark(s)
                m = mission(s["mission"])
                pills = [(mmark(m)[0], mmark(m)[1], s["mission"]), (G["session"], "dim", s["role"]),
                         (G["model"], "violet", s["model"]), (G["host"], "dim", s["host"])]
                rows.append((g, gs, s["id"], f"{s['role'].capitalize()} of {m['title']}" +
                             (f" {G['dot']} {s['how']}" if s["how"] else ""), pills, f"{sdur(s):>7}"))
            self.list_rows(win, "sessions", rows, top=5)

    def view_decisions(self, win):
        self.topbar(win, "Decisions")
        self.view_tabs(win, "decisions")
        rows = [(G["decision"], DECISION_STYLE[d["state"]], d["id"], d["title"],
                 [(G["dot"], DECISION_KINDS[d["kind"]], d["kind"]),
                  (G["dot"], DECISION_SIZES[d["size"][0]], f"size {d['size'][0]}"),
                  *([(G["bet"], "green", d["authorizes"][0])] if d["authorizes"] else []),
                  (G["dot"], DECISION_STYLE[d["state"]], d["state"])], "")
                for d in self.items("decisions")]
        self.list_rows(win, "decisions", rows, top=5)

    def view_drives(self, win):
        self.topbar(win, "Drives")
        self.view_tabs(win, "drives")
        rows = []
        for d in self.items("drives"):
            size = sum(len("\n".join(c)) for c in d["files"].values())
            pills = [(G["dot"], "violet" if d["scope"] == "project" else "dim", d["scope"]),
                     (G["dot"], "dim", d["lifetime"]), (G["dot"], "dim", d["layout"] + " layout"),
                     (G["session"], "dim", d["writers"]),
                     (G["file"], "dim", f"{len(d['files'])} files"), (G["dot"], "faint", f"{size} B")]
            if d["mission"]:
                m = mission(d["mission"])
                pills.insert(0, (mmark(m)[0], mmark(m)[1], m["id"]))
            g, gs = (G["drive"], "fg") if d["state"] == "active" else (G["drive"], "faint")
            title = d["name"] + ("" if d["state"] == "active" else "  (cleaned)")
            rows.append((g, gs, d["id"], title, pills, d["head"]))
        self.list_rows(win, "drives", rows, top=5)

    @staticmethod
    def pref_rows():
        return [("theme", i) for i in range(len(THEMES))] + [("motion", None), ("backdrop", None)]

    @staticmethod
    def settings_rows():
        return [("agent", i) for i in range(len(AGENTS))] + [("flow", i) for i in range(len(FLOW))] + \
            [("gate", i) for i in range(len(GATES))]

    def view_settings(self, win):
        """The factory's settings, shared by everyone on the project: who runs each role, how the
        flow goes, who acts at each gate. Preferences are one person's display."""
        self.topbar(win, "Settings")
        h, w = win.getmaxyx()
        sel = self.row.get("settings", 0)
        y = 2
        heads = {("agent", 0): "AGENTS   the model and effort of each role",
                 ("flow", 0): "FLOW", ("gate", 0): "GATES   who acts at each gate"}
        rows = self.settings_rows()
        # the rows scroll with the selection on a short screen
        first = max(0, sel - (h - 12))
        for i, (kind, arg) in enumerate(rows):
            head = heads.get((kind, arg))
            if i < first:
                continue
            if head:
                y += 1
                put(win, y, 2, head, C["faint"])
                y += 2
            if y >= h - 2:
                break
            on = i == sel and self.focus == "content"
            if on:
                put(win, y, 1, " " * (w - 2), C["sel"])
            if kind == "agent":
                role, model, effort = AGENTS[arg]
                put(win, y, 3, G["session"], C["dim"] if not on else C["sel"])
                put(win, y, 6, role, (C["fg"] | curses.A_BOLD) if not on else (C["sel"] | curses.A_BOLD))
                put(win, y, 20, f"{G['model']} {model}", C["violet"] if not on else C["sel"])
                put(win, y, 34, f"effort {effort}", C["dim"] if not on else C["sel"])
            elif kind == "flow":
                name, value = FLOW[arg]
                put(win, y, 3, G["dot"], C["dim"] if not on else C["sel"])
                put(win, y, 6, name, (C["fg"] | curses.A_BOLD) if not on else (C["sel"] | curses.A_BOLD))
                put(win, y, w - 4 - len(value), value, C["accent"] if not on else C["sel"])
            else:
                name, pol = GATES[arg]
                put(win, y, 3, G["needs"] if pol == "human" else G["dot"], C["accent"] if not on else C["sel"])
                put(win, y, 6, name, (C["fg"] | curses.A_BOLD) if not on else (C["sel"] | curses.A_BOLD))
                put(win, y, w - 14, f"{pol:>10}", C[{"human": "accent", "veto 2h": "yellow", "auto": "green"}[pol]]
                    if not on else C["sel"])
                if name in FIXED_GATES:
                    put(win, y, w - 24, "fixed", C["faint"] if not on else C["sel"])
            y += 1
        put(win, h - 1, 2, "⏎ cycle a model or a gate; the rest from minifactory config", C["faint"])

    def view_preferences(self, win):
        self.topbar(win, "Preferences")
        h, w = win.getmaxyx()
        sel = self.row.get("preferences", 0)
        y = 3
        put(win, y, 2, "THEME", C["faint"])
        y += 2
        for i, (kind, arg) in enumerate(self.pref_rows()):
            if kind == "motion":
                y += 1
                put(win, y, 2, "HOME PAGE", C["faint"])
                y += 2
            if y >= h - 2:
                break
            on = i == sel and self.focus == "content"
            if on:
                put(win, y, 1, " " * (w - 2), C["sel"])
            if kind == "theme":
                name, desc, rich_cols, basic = THEMES[arg]
                cur = SETTINGS["theme"] == arg
                put(win, y, 3, "●" if cur else "○", C["accent"] if cur and not on else (C["sel"] if on else C["dim"]))
                put(win, y, 6, name, (C["fg"] | curses.A_BOLD) if not on else (C["sel"] | curses.A_BOLD))
                put(win, y, 16, clip(desc, w - 50), C["dim"] if not on else C["sel"])
                # a swatch of the theme's ten steps, drawn in its own colours
                for k in range(10):
                    curses_pair = self.swatch_pair(arg, k)
                    put(win, y, w - 26 + k * 2, "██", curses_pair)
            else:
                label = {"motion": "Motion", "backdrop": "Forge background"}[kind]
                hint = {"motion": "the forge and the shimmer on the name move",
                        "backdrop": "the dithered forge behind the home page"}[kind]
                val = SETTINGS[kind]
                put(win, y, 3, "◉" if val else "○", C["accent"] if val and not on else (C["sel"] if on else C["dim"]))
                put(win, y, 6, label, (C["fg"] | curses.A_BOLD) if not on else (C["sel"] | curses.A_BOLD))
                put(win, y, 26, clip(hint, w - 50), C["dim"] if not on else C["sel"])
                put(win, y, w - 8, "on" if val else "off", C["accent"] if val else C["faint"])
            y += 1
        put(win, h - 1, 2, "⏎ apply   your display only; the factory's settings are under Factory", C["faint"])

    SWATCH = {}

    def swatch_pair(self, theme, k):
        # a private pair per swatch cell, so previews keep their colours whatever theme is on
        key = (theme, k)
        if key not in App.SWATCH:
            n = 200 + theme * 10 + k
            _, _, rich_cols, basic = THEMES[theme]
            curses.init_pair(n, (rich_cols if RICH[0] else basic)[k], -1)
            App.SWATCH[key] = curses.color_pair(n)
        return App.SWATCH[key]

    def view_deliveries(self, win):
        lay = self.layout["deliveries"]
        self.topbar(win, "Deliveries", [("Board", lay == "board"), ("List", lay == "list")])
        self.view_tabs(win, "deliveries")
        if self.is_board("deliveries"):
            self.board(win, "deliveries", self.COLUMNS["deliveries"], self.items("deliveries"), self.record_card, 6)
            return
        rows = []
        for ini in self.items("deliveries"):
            g, gs = DELIVERY_STYLE[ini["state"]]
            bar, done, total = progress(ini)
            ms = [mission(m) for m in ini["missions"]]
            kind, srcs = ini["origin"]
            pills = [(G["arrow"], "dim", f"{kind}" + (f" {srcs[0]}" if kind == "pitch" else "")),
                     (bar, "green" if done == total else "accent", f"{done}/{total}") if total
                     else (G["dot"], "faint", "no missions yet")]
            plan = plan_of(ini["id"])
            if ini["state"] == "draft":
                pills.append((G["needs"], "accent", f"plan proposed in {plan['id']}" if plan else "propose its plan"))
            elif ini["state"] == "planned" and plan:
                pills.append((G["decision"], "dim", f"planned by {plan['id']}"))
            elif ini["state"] == "review":
                pills.append((G["needs"], "accent", "review: is its goal met?"))
            running = sum(1 for m in ms if live_of(m["id"]))
            if running:
                pills.append((G["running"], "yellow", f"{running} running"))
            needs = sum(1 for m in ms if m.get("needs") or m.get("held"))
            if needs:
                pills.append((G["needs"], "accent", f"{needs} need you"))
            rows.append((g, gs, ini["id"], ini["title"], pills, f"{ini['age']:>4}"))
        self.list_rows(win, "deliveries", rows, top=5)

    def view_research(self, win):
        """What was learnt outside the code, each with when it was last checked and what it feeds."""
        self.topbar(win, "Research")
        self.view_tabs(win, "research")
        rows = []
        for x in self.items("research"):
            st = RESEARCH_STYLE[x["state"]]
            pills = [(G["dot"], RESEARCH_KINDS[x["kind"]], x["kind"]),
                     (G["clock"], st, f"checked {x['checked']} ago" if x["state"] == "current" else f"stale: {x['checked']}"),
                     (G["arrow"], "accent", f"feeds {len(x['feeds'])}")]
            rows.append((G["note"], st, x["id"], x["title"], pills, ""))
        self.list_rows(win, "research", rows, top=5)

    def view_tickets(self, win, page="tickets", title="Tickets"):
        lay = self.layout[page]
        self.topbar(win, title, [("Board", lay == "board"), ("List", lay == "list")])
        self.view_tabs(win, page)
        if self.is_board(page):
            self.board(win, page, TICKET_COLUMNS, self.items(page), self.ticket_card, 6)
            return
        rows = []
        for t in self.items(page):
            name, ts = TICKET_TYPES[t["type"]]
            st = t["status"]
            pills = [(G["dot"], ts, name)] if page == "tickets" else []
            pills.append((G["dot"], {"urgent": "red", "high": "orange"}.get(t["priority"], "dim"), t["priority"]))
            m = closer_of(t["id"])
            if m:
                pills.append((mmark(m)[0], mmark(m)[1], m["id"]))
            elif st == "shaping":
                pills.append((G["pitch"], "violet", next(x for x in t["links"] if x.startswith("PIT-"))))
            else:
                pills.append((G["user"], "faint", t["source"].split(":")[0]))
            pills.append((TICKET_GLYPH[st], TICKET_STYLE[st], st))
            rows.append((TICKET_GLYPH[st], TICKET_STYLE[st], t["id"], t["title"], pills, f"{t['age']:>4}"))
        self.list_rows(win, page, rows, top=5)

    def view_initiatives(self, win):
        """The strategic level: each initiative's measure against its target, and what serves it."""
        lay = self.layout["initiatives"]
        self.topbar(win, "Initiatives", [("Board", lay == "board"), ("List", lay == "list")])
        self.view_tabs(win, "initiatives")
        if self.is_board("initiatives"):
            self.board(win, "initiatives", self.COLUMNS["initiatives"], self.items("initiatives"), self.record_card, 6)
            return
        h, w = win.getmaxyx()
        sel = self.row.get("initiatives", 0)
        y = 5
        for i, o in enumerate(self.items("initiatives")):
            if y + 5 > h:
                break
            on = i == sel and self.focus == "content"
            st = INITIATIVE_STYLE[o["state"]]
            card = box(win, y, 2, 5, w - 4, C["accent"] if on else C["faint"])
            put(card, 1, 2, INITIATIVE_GLYPH[o["state"]], C[st])
            put(card, 1, 4, o["id"], C["dim"])
            put(card, 1, 14, clip(o["title"], w - 50), C["fg"] | curses.A_BOLD)
            put(card, 1, w - 30, f"{o['period']} {G['dot']} {o['state']}", C[st])
            frac = ini_frac(o)
            bw = max(10, min(40, w - 60))
            k = round(frac * bw)
            put(card, 2, 4, G["on"] * k + G["off"] * (bw - k), C["green"] if frac >= 1 else C["accent"])
            put(card, 2, 6 + bw, f"{o['now']} / {o['target']} {o['measure']}", C["fg"])
            put(card, 2, w - 18, self.spark(o["history"], 10), C[st])
            dl = [d["id"] for d in DELIVERIES if d.get("initiative") == o["id"]]
            pt = [p["id"] for p in PITCHES if p.get("initiative") == o["id"] and p["state"] != "dropped"]
            put(card, 3, 4, clip(f"{len(pt)} pitches {G['dot']} deliveries {', '.join(dl) or 'none'}", w - 12), C["faint"])
            y += 5

    def view_checks(self, win):
        """The workflow runs of the pull requests minifactory opened, newest first, read from
        GitHub; one strip of jobs a row, and what the run led to."""
        self.topbar(win, "Checks")
        rows = []
        for r in CHECK_RUNS:
            g, gs = cmark(r["state"])
            m = mission(r["mission"])
            strip = "".join(cmark(j["state"])[0] for j in r["jobs"])
            done = sum(1 for j in r["jobs"] if j["state"] == "passed")
            ran = sum(1 for j in r["jobs"] if j["state"] not in ("skipped", "cancelled"))
            pills = [(mmark(m)[0], mmark(m)[1], m["id"]), (G["merge"], "dim", f"PR #{r['pr']}"),
                     (G["commit"], "dim", r["head"]), ("", "dim", strip), (G["dot"], gs, f"{done}/{ran}")]
            title = f"{m['title']} {G['dot']} {r['then']}"
            rows.append((g, gs, r["id"], title, pills, f"{rdur(r):>6}"))
        self.list_rows(win, "checks", rows, top=3)

    def section_tabs(self, win, names, cur, hint):
        h, w = win.getmaxyx()
        x = 2
        for i, name in enumerate(names):
            label = f" {name} "
            put(win, 3, x, label, (C["sel"] | curses.A_BOLD) if i == cur else C["dim"])
            x += len(label) + 1
        if x + 2 <= w - 2 - len(hint):
            put(win, 3, w - 2 - len(hint), hint, C["faint"])

    def map_rows(self, sec=None):
        """The rows of a section of the Product or of the Architecture page, as
        (kind, obj) for opening."""
        sec = sec or MAP_SECTIONS[self.map_sec]
        if sec == "Features":
            order = {k: i for i, k in enumerate(FEATURE_STYLE)}
            return [("feature", f) for f in sorted(FEATURES, key=lambda f: (order[f["status"]], f["id"]))]
        if sec == "Glossary":
            return [("term", c) for c in TERMS]
        if sec == "Components":
            return [("component", c) for c in COMPONENTS]
        if sec == "Libraries":
            order = {k: i for i, (k, _) in enumerate(TECH_RINGS)}
            return [("tech", t) for t in sorted(TECH, key=lambda t: order[t["ring"]])]
        if sec == "Tools":
            order = {k: i for i, (k, _) in enumerate(TECH_RINGS)}
            return [("tool", t) for t in sorted(TOOLS, key=lambda t: order[t["ring"]])]
        if sec == "Conventions":
            return [("convention", c) for c in CONVENTIONS]
        if sec == "Pitfalls":
            return [("pitfall", x) for x in PITFALLS]
        if sec == "Third parties":
            return [("party", p) for p in THIRD_PARTIES]
        return []

    def view_map(self, win):
        h, w = win.getmaxyx()
        warns = map_check()
        self.topbar(win, "Product")
        status = f"{G['warn']} product check: {len(warns)}" if warns else f"{G['check']} product check"
        put(win, 0, w - 2 - len(status), status, C["orange"] if warns else C["green"])
        self.section_tabs(win, MAP_SECTIONS, self.map_sec, "tab section   ⏎ open")
        sec = MAP_SECTIONS[self.map_sec]
        if sec == "Identity":
            y = 5
            def block(title, lines, style):
                nonlocal y
                if y >= h - 1:
                    return
                put(win, y, 2, title, C["faint"])
                y += 1
                for line in lines:
                    for part in textwrap.wrap(line, w - 8) or [""]:
                        put(win, y, 4, part, C[style])
                        y += 1
                y += 1
            block("VISION", [IDENTITY["vision"]], "fg")
            block("FOR", [f"{G['dot']} {x}" for x in IDENTITY["for"]], "fg")
            block("PROBLEM", [IDENTITY["problem"]], "dim")
            block("PRINCIPLES  we prefer the first over the second", [f"{G['check']} {x}" for x in IDENTITY["principles"]], "fg")
            block("NOT GOALS", [f"{G['fail']} {x}" for x in IDENTITY["non_goals"]], "dim")
            if warns and y < h - 2:
                put(win, y, 2, "PRODUCT CHECK", C["faint"])
                for i, (eid, why) in enumerate(warns[: h - y - 2]):
                    put(win, y + 1 + i, 4, f"{G['warn']} {eid}  {why}", C["orange"])
            return
        self.map_list(win, "map", self.map_rows(), top=5)

    def map_list(self, win, page, items, top=3):
        rows = []
        for kind, o in items:
            if kind == "feature":
                st = FEATURE_STYLE[o["status"]]
                pills = [(G["dot"], st, o["status"])]
                if o["proofs"]:
                    pills.append((G["check"], "green", f"{len(o['proofs'])} check" + ("s" if len(o["proofs"]) > 1 else "")))
                else:
                    pills.append((G["warn"], "orange", "no check"))
                pills += [(G["decision"], "accent", d) for d in o["decisions"][:1]]
                pills.append((G["release"], "dim", o["release"]))
                rows.append((G[o["status"]], st, o["id"], o["title"], pills, ""))
            elif kind == "term":
                used = sum(1 for f in FEATURES if o["id"] in f["terms"])
                rows.append((G["dot"], "accent", o["id"], f"{o['term']}: {o['def']}",
                             [(G["arrow"], "dim" if used else "orange", f"{used} features")], ""))
            elif kind == "component":
                rows.append((G["file"], "dim", o["id"], f"{o['name']}: {o['does']}",
                             [(G["file"], "dim", o["path"])] + [(G["arrow"], "faint", u) for u in o["uses"]], ""))
            elif kind == "tool":
                ring_style = dict(TECH_RINGS)[o["ring"]]
                rows.append((G["dot"], ring_style, o["ring"], f"{o['name']}: {o['does']}",
                             [(G["dot"], "dim", " · ".join(o["where"])), (G["arrow"], "accent", o["why"])], ""))
            elif kind == "convention":
                by_review = o["enforced"] == "review"
                pills = [(G["warn"] if by_review else G["check"], "orange" if by_review else "green", o["enforced"]),
                         (G["arrow"], "accent", o["why"])]
                if o["broken"]:
                    pills.append((G["fail"], "orange" if o["broken"] >= 3 else "dim", f"broken {o['broken']}x"))
                rows.append((G["dot"], "accent", o["id"], o["rule"], pills, ""))
            elif kind == "pitfall":
                # DEC-0089: an entry cites the code it speaks of; a changed citation is shown, never hidden
                conf = ((G["warn"], "orange", "stale") if o.get("stale")
                        else (G["check"], "faint", f"confirmed {o['confirmed']}"))
                rows.append((G["warn"], "violet", o["id"], o["title"],
                             [(G["file"], "dim", o.get("cites", ", ".join(o["paths"]))), conf,
                              (G["arrow"], "faint", f"from {o['from']}")], ""))
            elif kind == "party":
                ring_style = dict(TECH_RINGS)[o["ring"]]
                rows.append((G["dot"], ring_style, o["ring"], f"{o['name']}: {o['use']}",
                             [(G["cost"], "dim", o["cost"]), (G["arrow"], "accent", o["why"])], ""))
            else:
                ring_style = dict(TECH_RINGS)[o["ring"]]
                rows.append((G["dot"], ring_style, o["ring"], o["name"],
                             [(G["dot"], "dim", o["kind"]), (G["arrow"], "accent", o["why"])], ""))
        self.list_rows(win, page, rows, top=top)

    # ------------------------------------------------------------ the stack (proposal)
    def stack_status(self, win):
        """`minifactory architecture check`: a guard against rot, as the Product has."""
        h, w = win.getmaxyx()
        warns = stack_check()
        status = f"{G['warn']} architecture check: {len(warns)}" if warns else f"{G['check']} architecture check"
        put(win, 0, w - 2 - len(status), status, C["orange"] if warns else C["green"])
        for i, (eid, why) in enumerate(warns[:3]):
            put(win, h - 2 - i, 2, clip(f"{G['warn']} {eid}  {why}", w - 4), C["orange"])

    def view_architecture(self, win):
        """How the product is built: its components, the libraries and tools it uses, the
        services it depends on; one page, a section each, under one check."""
        self.topbar(win, "Architecture")
        self.stack_status(win)
        self.section_tabs(win, ARCH_SECTIONS, self.arch_sec, "tab section")
        self.map_list(win, "architecture", self.map_rows(ARCH_SECTIONS[self.arch_sec]), top=5)

    def view_bench(self, win):
        lay = self.layout["bench"]
        self.topbar(win, "Bench", [("Board", lay == "board"), ("List", lay == "list")])
        self.view_tabs(win, "bench")
        if self.is_board("bench"):
            self.board(win, "bench", self.COLUMNS["bench"], self.items("bench"), self.record_card, 6)
            return
        rows = []
        for b in self.items("bench"):
            st = BENCH_STYLE[b["state"]]
            alive = [c for c in b["candidates"] if c["verdict"] != "dropped"]
            pills = [(G["dot"], "dim", b["kind"]), (G["dot"], st, BENCH_STAGES[BENCH_STAGE[b["state"]]].lower())]
            if b["waiting"]:
                pills.append((G["needs"], "accent", "your turn"))
            elif b["recommend"]:
                pills.append((G["check"], "green", clip(b["recommend"]["choice"], 22)))
            else:
                pills.append((G["dot"], "dim", f"{len(alive)} of {len(b['candidates'])} left"))
            rows.append((G.get(b["state"], G["dot"]), st, b["id"], b["title"], pills, f"{b['age']:>4}"))
        self.list_rows(win, "bench", rows, top=5)

    def ticket_card(self, card, t, iw, on):
        """The column is the status: the card says the type, what moves it, and the priority."""
        name, ts = TICKET_TYPES[t["type"]]
        put(card, 1, 2, t["id"], C["dim"])
        self.corner(card, t["age"], C["faint"])
        put(card, 2, 2, TICKET_GLYPH[t["status"]], C[TICKET_STYLE[t["status"]]])
        put(card, 2, 4, clip(t["title"], iw - 2), C["fg"] | (curses.A_BOLD if on else 0))
        m = closer_of(t["id"])
        if t["type"] == "QST" and t["state"] == "open":
            who = t["route"][-1][0]
            line, st = ("waits on you" if who == "human" else f"routed to {who}"), "accent"
        elif m:
            line, st = f"{G['arrow']} {m['id']} {m['state']}", "dim"
        elif t["status"] == "triage":
            line, st = "to triage", "accent"
        else:
            line, st = t["source"], "faint"
        put(card, 3, 2, clip(line, iw), C[st])
        pr = {"urgent": "red", "high": "orange"}.get(t["priority"], "faint")
        put(card, 4, 2, clip(f"{name} {G['dot']} {t['priority']}", iw), C[pr if pr != "faint" else ts])

    def record_card(self, card, o, iw, on):
        """A card for a sketch, a bench, an initiative, a delivery or a release: the column is
        its state, so the card says what that state does not."""
        oid = o["id"]
        title = o.get("title") or ", ".join(d["title"] for d in DELIVERIES if d["id"] in o["deliveries"]) \
            or f"{len(o['missions'])} missions"
        put(card, 1, 2, oid, C["dim"])
        self.corner(card, o.get("age", ""), C["faint"])
        if oid.startswith("SKT"):
            g, gs = G["sketch"], SKETCH_STYLE[o["status"]]
            line, st = ("choose a variant", "accent") if o["status"] == "in review" else \
                ((f"variant {o['chosen']} chosen", "green") if o["chosen"] else (f"{len(o['variants'])} variants", "dim"))
            foot = f"{o['kind']} {G['dot']} " + " ".join(o["links"][:2])
        elif oid.startswith("BEN"):
            g, gs = G.get(o["state"], G["dot"]), BENCH_STYLE[o["state"]]
            alive = [c for c in o["candidates"] if c["verdict"] != "dropped"]
            if o["waiting"]:
                line, st = f"workshop round {len(o['workshop']) + 1}: your turn", "accent"
            elif o["recommend"]:
                line, st = f"{G['check']} {o['recommend']['choice']}", "green"
            else:
                line, st = f"{len(alive)} of {len(o['candidates'])} options left", "dim"
            foot = f"{o['kind']} {G['dot']} for " + " ".join(o["for"][:2])
        elif oid.startswith("INI"):
            g, gs = INITIATIVE_GLYPH[o["state"]], INITIATIVE_STYLE[o["state"]]
            k = round(ini_frac(o) * 10)
            line, st = f"{G['on'] * k}{G['off'] * (10 - k)} {o['now']}{o['unit']}/{o['target']}{o['unit']}", "accent"
            plan = next((d for d in DECISIONS if f"plan {oid}" in d["authorizes"]), None)
            if o["state"] == "draft":
                line, st = (f"plan proposed in {plan['id']}" if plan else "draft: propose its plan"), "accent"
            elif o["state"] == "review":
                line, st = "review: is the target reached?", "accent"
            foot = f"{o['period']} {G['dot']} {o['measure']}"
        elif oid.startswith("DLV"):
            g, gs = DELIVERY_STYLE[o["state"]]
            bar, done, total = progress(o)
            line, st = f"{bar} {done}/{total}", gs
            plan = plan_of(oid)
            if o["state"] == "draft":
                line, st = (f"plan proposed in {plan['id']}" if plan else "draft: propose its plan"), "accent"
            elif o["state"] == "planned":
                line, st = f"planned by {plan['id']}" if plan else "planned", "dim"
            elif o["state"] == "review":
                line, st = "review: goal met?", "accent"
            foot = f"from the {o['origin'][0]}" + (f" {G['dot']} {o['initiative']}" if o.get("initiative") else "")
        else:
            g, gs = G["release"], {"planned": "dim", "frozen": "accent", "candidate": "yellow", "released": "green"}[o["state"]]
            bar, done, total = progress(o)
            line, st = f"{bar} {done}/{total}" + (f" {G['dot']} {o['commit']}" if o["commit"] else ""), "dim"
            if o["state"] == "candidate":
                line, st = "candidate: cutting it waits on you", "accent"
            foot = " ".join(o["deliveries"]) or " ".join(o["missions"][:3])
        put(card, 2, 2, g, C[gs])
        put(card, 2, 4, clip(title, iw - 2), C["fg"] | (curses.A_BOLD if on else 0))
        put(card, 3, 2, clip(line, iw), C[st])
        put(card, 4, 2, clip(foot, iw), C["faint"])

    def pitch_card(self, card, pt, iw, on):
        put(card, 1, 2, pt["id"], C["dim"])
        self.corner(card, pt["age"], C["faint"])
        put(card, 2, 2, G[pt["state"]], C[PITCH_STYLE[pt["state"]]])
        put(card, 2, 4, clip(pt["title"], iw - 2), C["fg"] | (curses.A_BOLD if on else 0))
        if pt["state"] == "shaped":
            line, st = "waits on your bet", "accent"
        elif pt["state"] == "bet":
            line, st = f"{G['arrow']} {pt['delivery']}, the bet's delivery", "green"
        else:
            line, st = pt["appetite"] if pt["appetite"] != "-" else "no appetite yet", "dim"
        put(card, 3, 2, clip(line, iw), C[st])
        delta = " ".join(f"{k}{fid if fid.startswith('FEAT') else 'new'}" for k, fid, _ in pt["delta"]) or "no product delta"
        put(card, 4, 2, clip(f"{G['map']} {delta} {G['dot']} {len(pt['research'])} research", iw), C["faint"])

    def view_shaping(self, win):
        lay = self.layout["shaping"]
        self.topbar(win, "Shaping", [("Board", lay == "board"), ("List", lay == "list")])
        self.view_tabs(win, "shaping")
        if lay == "board" and self.views["shaping"][self.cur["shaping"]]["name"] != "Dropped":
            self.board(win, "shaping", PITCH_COLUMNS, self.items("shaping"), self.pitch_card, 6)
        else:
            rows = []
            for pt in self.items("shaping"):
                st = PITCH_STYLE[pt["state"]]
                pills = [(G["dot"], st, pt["state"])]
                if pt["appetite"] != "-":
                    pills.append((G["clock"], "dim", pt["appetite"]))
                pills += [(G["map"], "accent", f"{k}{fid if fid.startswith('FEAT') else 'new'}") for k, fid, _ in pt["delta"]]
                title = pt["title"] + (f"  {G['dot']} {pt['why']}" if pt.get("why") else "")
                rows.append((G[pt["state"]], st, pt["id"], title, pills, f"{pt['age']:>4}"))
            self.list_rows(win, "shaping", rows, top=5)

    def release_progress(self, r, width=10):
        ms = [mission(m) for m in r["missions"]]
        done = sum(1 for m in ms if m["state"] == "done")
        k = round(done / max(1, len(ms)) * width)
        return G["on"] * k + G["off"] * (width - k), done, len(ms)

    def view_releases(self, win):
        lay = self.layout["releases"]
        self.topbar(win, "Releases", [("Board", lay == "board"), ("List", lay == "list")])
        self.view_tabs(win, "releases")
        if self.is_board("releases"):
            self.board(win, "releases", self.COLUMNS["releases"], self.items("releases"), self.record_card, 6)
            return
        rows = []
        for r in self.items("releases"):
            st = RELEASE_STYLE[r["state"]]
            bar, done, total = self.release_progress(r)
            bump, _ = release_bump(r)
            pills = [(bar, "green" if done == total else "accent", f"{done}/{total}"), (G["dot"], st, r["state"]),
                     (G["arrow"], "violet", bump)]
            if r["slipped"]:
                pills.append((G["arrow"], "orange", f"{len(r['slipped'])} slipped"))
            if r["commit"]:
                pills.append((G["commit"], "dim", r["commit"]))
            names = ", ".join(next(i["title"] for i in DELIVERIES if i["id"] == x) for x in r["deliveries"])
            rows.append((G[r["state"]], st, r["id"], names or f"{total} missions", pills, f"{r['age']:>10}"))
        self.list_rows(win, "releases", rows, top=5)

    # ------------------------------------------------------------ charts
    SPARK = "▁▂▃▄▅▆▇█"

    def head(self, win, y, x, w, title, sub=""):
        """A section title in capitals and what it shows in grey; the content starts two rows
        below, and blank rows rather than rules keep the sections apart."""
        put(win, y, x, title.upper(), C["fg"] | curses.A_BOLD)
        if sub:
            put(win, y, x + len(title) + 2, clip(sub, w - len(title) - 4), C["faint"])

    def meter(self, win, y, x, width, value, top, style, marks=()):
        """A bar of `width` cells filled to value/top, with marks (position, glyph, style) on it."""
        k = max(0, min(width, round(value / top * width)))
        put(win, y, x, (G["on"] if not ASCII else "#") * k, C[style])
        put(win, y, x + k, (G["off"] if not ASCII else ".") * (width - k), C["faint"])
        for at, glyph, st in marks:
            put(win, y, x + max(0, min(width - 1, round(at / top * width))), glyph, C[st] | curses.A_BOLD)

    def spark(self, values, width, lo=None, hi=None):
        """One row of blocks, the last `width` values resampled."""
        if not values:
            return ""
        vs = [values[int(i * len(values) / width)] for i in range(width)] if len(values) >= width else values
        lo = min(vs) if lo is None else lo
        hi = max(vs) if hi is None else hi
        ramp = self.SPARK if not ASCII else "_.-=#"
        return "".join(ramp[min(len(ramp) - 1, int((v - lo) / max(1e-9, hi - lo) * (len(ramp) - 1)))] for v in vs)

    QUADS = " ▘▝▀▖▌▞▛▗▚▐▜▄▙▟█"

    def gauge(self, win, y, x, w, value, top, rows):
        """A half dial: a solid ring, green, orange then red from left to right, and a needle
        from the hub to the value. The ring is in quadrant blocks, two by two in a cell, so it
        reads solid; the needle is in braille, two by four, so it reads thin. The needle stays
        inside the ring, so no cell needs both. Returns the rows it took."""
        if ASCII:
            cells = max(6, w)
            k = min(cells - 1, int(value / top * cells))
            put(win, y, x + k, "v", C["fg"] | curses.A_BOLD)
            for i in range(cells):
                zone = "green" if i < cells * 0.45 else ("orange" if i < cells * 0.8 else "red")
                put(win, y + 1, x + i, "=", C[zone])
            return 2
        # lengths in cell widths: a cell is about twice as tall as it is wide
        cx, cy = w / 2, rows * 2
        r = min(w / 2, rows * 2)
        ring = max(1.0, r / 4.5)

        def zone(px, py):
            frac = 1 - math.atan2(cy - py, px - cx) / math.pi
            return "green" if frac < 0.45 else ("orange" if frac < 0.8 else "red")

        drawn = set()
        for j in range(rows):
            for i in range(w):
                q = 0
                for sy in (0, 1):
                    for sx in (0, 1):
                        px, py = i + (sx + 0.5) / 2, j * 2 + sy + 0.5
                        if r - ring <= math.hypot(px - cx, cy - py) <= r:
                            q |= 1 << (sy * 2 + sx)
                if q:
                    drawn.add((j, i))
                    put(win, y + j, x + i, self.QUADS[q], C[zone(i + 0.5, j * 2 + 1)])
        bits = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]]
        a = math.pi * (1 - min(1.0, max(0.0, value / top)))
        length = r - ring - 0.4
        needle = {}
        for k in range(int(length * 16) + 1):
            t = length * k / (length * 16)
            px, py = cx + t * math.cos(a), cy - t * math.sin(a) - 0.25
            i, j = int(px), int(py / 2)
            if 0 <= j < rows and 0 <= i < w and (j, i) not in drawn:
                bx, by = min(1, int((px - i) * 2)), min(3, int((py - j * 2) * 2))
                needle[(j, i)] = needle.get((j, i), 0) | bits[by][bx]
        for (j, i), bb in needle.items():
            put(win, y + j, x + i, chr(0x2800 + bb), C["fg"] | curses.A_BOLD)
        put(win, y + rows - 1, x + int(cx), "●", C["fg"] | curses.A_BOLD)
        return rows

    def chart(self, win, y, x, w, h, lines, top, unit="%"):
        """Several series on one braille grid, each in its colour, with a 0 and a top label."""
        if ASCII or h < 3 or w < 20:
            return
        bits = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]]
        gw = w - 7
        cells = {}
        for values, style in lines:
            n = len(values)
            prev = None
            for px in range(gw * 2):
                # linear between the daily points, so a line reads as a line and not as steps
                pos = px / max(1, gw * 2 - 1) * (n - 1)
                i0 = int(pos)
                i1 = min(n - 1, i0 + 1)
                v = values[i0] + (values[i1] - values[i0]) * (pos - i0)
                py = int((1 - v / top) * (h * 4 - 1))
                py = max(0, min(h * 4 - 1, py))
                # join to the previous point, so a line has no holes
                span = range(min(py, prev), max(py, prev) + 1) if prev is not None else [py]
                for yy in span:
                    key = (yy // 4, px // 2)
                    b, _ = cells.get(key, (0, style))
                    cells[key] = (b | bits[yy % 4][px % 2], style)
                prev = py
        put(win, y, x, f"{top:>4.0f}{unit}" if unit == "%" else f"{unit}{top:>3.0f}", C["faint"])
        put(win, y + h - 1, x, f"{0:>4}{unit}" if unit == "%" else f"{unit}{0:>3}", C["faint"])
        for (cy, cx), (b, style) in cells.items():
            put(win, y + cy, x + 7 + cx, chr(0x2800 + b), C[style])

    def view_production(self, win):
        self.topbar(win, "Production")
        self.section_tabs(win, PRODUCTION_SECTIONS, self.prod_sec, "tab section")
        if PRODUCTION_SECTIONS[self.prod_sec] == "Overview":
            self.health_production(win)
        else:
            self.health_time(win)

    def view_health(self, win):
        h, w = win.getmaxyx()
        self.topbar(win, "Health")
        sec = HEALTH_SECTIONS[self.sig_sec]
        self.section_tabs(win, HEALTH_SECTIONS, self.sig_sec, "tab section   ⏎ open")
        if sec == "Overview":
            self.signals_overview(win)
            return
        if sec == "Improvements":
            rows = []
            for o in OPTIMIZATIONS:
                st = OPT_STYLE[o["state"]]
                pills = [(G["dot"], st, o["state"]), (G["clock"], "dim", "payback " + o["payback"].split(" at ")[0])]
                rows.append((G[o["state"]] if o["state"] in G else G["dot"], st, o["id"], o["title"], pills, f"{o['age']:>4}"))
            self.list_rows(win, "health", rows, top=5)
            o = OPTIMIZER
            put(win, h - 2, 2, clip(f"{G['signal']} inspection {o['session']} ran after {o['after']}, every {o['every']} missions, "
                                    f"read {o['read']}. {len(o['below'])} ideas under the bar were not proposed.", w - 4), C["faint"])
            return
        if sec == "Inspections":
            self.health_inspections(win)
            return
        rows = []
        for c in CLUSTERS:
            st = SIGNAL_STYLE[c["state"]]
            sessions = len({x[2] for x in c["signals"]})
            pills = [(G["dot"], st, c["state"]), (G["signal"], "dim", f"{len(c['signals'])} in {sessions} sessions")]
            rows.append((G["signal"], st, c["id"], c["title"], pills, f"{c['age']:>4}"))
        self.list_rows(win, "health", rows, top=5)

    def health_inspections(self, win):
        """The service book: the last inspection's checkpoints against the one before, then
        every report. `minifactory agents inspection run` adds one."""
        h, w = win.getmaxyx()
        last = INSPECTIONS[0]
        y = 5
        self.head(win, y, 2, w - 4, "Last inspection",
                  f"{last['id']} after {last['after']} {G['dot']} {last['trigger']} {G['dot']} {last['age']} ago {G['dot']} {last['session']}")
        y += 2
        nw = max(len(n) for n, *_ in last["checks"]) + 2
        for name, state, now, before in last["checks"]:
            if y >= h - 6:
                break
            put(win, y, 2, G["dot"] if ASCII else "●", C[INS_STYLE[state]])
            put(win, y, 4, name, C["fg"])
            put(win, y, 4 + nw, clip(now, 34), C[INS_STYLE[state]] if state != "green" else C["fg"])
            put(win, y, 4 + nw + 36, clip(f"was {before}", max(0, w - nw - 46)), C["faint"])
            y += 1
        y += 1
        put(win, y, 2, clip(f"Mailbox sorted: {last['sorted']}. Made: {last['made']}.", w - 4), C["dim"])
        y += 2
        if y < h - 2:
            self.head(win, y, 2, w - 4, "Reports", "the factory's service book")
            y += 2
        for r in INSPECTIONS:
            if y >= h - 1:
                break
            put(win, y, 2, clip(f"{r['id']}  after {r['after']}  {G['dot']}  {r['trigger']}  {G['dot']}  {r['made']}", w - 12), C["fg"])
            put(win, y, w - 8, f"{r['age']:>5}", C["faint"])
            y += 1

    def gantt(self, win, y, x, width, rows, total=None):
        """A Gantt of shares: one row a part, its name on the left, its block starting where the
        block above ends, its share written in it (after it when too small), a note on the right.
        Order and size read at once, which one bar cut into segments does not give. Returns the
        row after the last."""
        h, _ = win.getmaxyx()
        total = total or sum(v for _, v, _, _ in rows) or 1
        lw = max(len(name) for name, *_ in rows) + 2
        nw = max((len(note) for *_, note in rows), default=0)
        # room after the bar for a share too small to hold its label
        gw = max(20, width - lw - nw - 8)
        at = 0.0
        for name, v, st, note in rows:
            if y >= h - 1:
                break
            share = v / total
            x0, x1 = round(at * gw), max(round(at * gw) + 1, round((at + share) * gw))
            at += share
            put(win, y, x, name, C["dim"])
            label = f"{share * 100:.0f}%"
            block = x1 - x0
            if block >= len(label) + 2:
                put(win, y, x + lw + x0, f" {label} ".center(block), C[st] | curses.A_REVERSE | curses.A_BOLD)
            else:
                put(win, y, x + lw + x0, ("█" if not ASCII else "#") * block, C[st])
                put(win, y, x + lw + x1 + 1, label, C[st])
            if note:
                put(win, y, x + lw + gw + 6, note, C["fg"])
            y += 1
        return y

    def stacked(self, win, y, x, width, parts):
        """One horizontal bar cut into coloured segments, each as wide as its share."""
        total = sum(v for v, _ in parts) or 1
        at = 0.0
        for v, style in parts:
            a, at = round(at), at + v / total * width
            seg = round(at) - a
            if seg > 0:
                put(win, y, x + a, ("█" if not ASCII else "#") * seg, C[style])

    def health_time(self, win):
        """Where the time goes, from the telemetry: the last 30 days, then mission by mission."""
        h, w = win.getmaxyx()
        y = 6
        self.head(win, y, 2, w - 4, "Last 30 days", "from ready to merged, the time by phase, in the order a mission meets them")
        y = self.gantt(win, y + 2, 2, w - 4, [(name, TIME_30D[k], st, "") for k, name, st in PHASES]) + 2
        if y + 4 >= h:
            return
        self.head(win, y, 2, w - 4, "By mission", "minutes in each phase")
        y += 1
        longest = max(sum(t.values()) for _, t, _ in TIME)
        lw = 36
        width = max(10, w - lw - 16)
        for i, (mid, t, now) in enumerate(TIME):
            yy = y + 1 + i
            if yy >= h - 2:
                break
            m = mission(mid)
            put(win, yy, 2, mmark(m)[0], C[mmark(m)[1]])
            put(win, yy, 4, f"{mid} {clip(m['title'], lw - 14)}", C["dim"])
            total = sum(t.values())
            self.stacked(win, yy, lw, round(width * total / longest), [(t[k], st) for k, _, st in PHASES])
            put(win, yy, lw + width + 2, f"{total:>3} min", C["fg"])
            put(win, yy, lw + width + 10, clip(now, w - lw - width - 11), C["faint"])
        yy = y + 2 + len(TIME)
        if yy < h - 1:
            put(win, yy, 2, clip(f"median 38 min {G['dot']} p90 1h52 {G['dot']} the human holds 22% of the time, "
                                 f"the factory 78%", w - 4), C["faint"])

    def view_cost(self, win):
        """What the factory costs: the figures, the budget, the month day by day, then where the
        money goes and the missions that cost the most."""
        h, w = win.getmaxyx()
        self.topbar(win, "Cost")
        c = COST
        budget, warn = 300.0, 0.8
        day, days = 21, 31
        projected = c["month"] / day * days
        y = 3
        self.head(win, y, 2, w - 4, "This month", f"December, day {day} of {days}")
        y += 2
        last, first = c["per_mission"][-1], c["per_mission"][0]
        month = (c["month"] - c["last_month"]) / c["last_month"] * 100
        used = c["month"] / budget * 100
        over = projected > budget * warn
        # the budget first, as the figure the others explain; then what was spent, what a merged
        # mission costs on average, and how much of the input the cache saved
        tiles = [("BUDGET USED", f"{used:.0f}%", "orange" if over else "accent",
                  f"${c['month']:.0f} of ${budget:.0f}, ${budget - c['month']:.0f} left", None, None),
                 ("SPENT", f"${c['month']:.0f}", "accent", f"{'↓' if month < 0 else '↑'} {abs(month):.0f}% on November",
                  month < 0, c["daily"]),
                 ("AVERAGE MISSION COST", f"${last:.2f}", "green", f"{'↓' if last < first else '↑'} "
                  f"{abs(last - first) / first * 100:.0f}% over 12 missions", last < first, c["per_mission"]),
                 ("FROM THE CACHE", f"{c['cache']}%", "yellow", "of the input", None, None)]
        tall = h >= 30
        # no frame: the label, the figure and its trend read as one column, and the page stays light
        th = 5 if tall else 3
        tw = (w - 4) // len(tiles)
        cell = G["on"] if not ASCII else "#"
        for i, (label, value, style, delta, good, series_) in enumerate(tiles):
            x = 2 + i * tw
            iw = tw - 4
            put(win, y, x, clip(label, iw), C["dim"])
            put(win, y + 1, x, value, C[style] | curses.A_BOLD)
            put(win, y + 2, x, clip(delta, iw), C["faint"] if good is None else C["green"] if good else C["red"])
            if not tall:
                continue
            if label == "BUDGET USED":
                # one glyph for both: what is spent in colour, what is left in grey
                bw = min(24, iw)
                k = round(c["month"] / budget * bw)
                put(win, y + 3, x, cell * k, C[style])
                put(win, y + 3, x + k, cell * (bw - k), C["faint"])
                put(win, y + 4, x, clip(f"{'▲' if not ASCII else '^'} ${projected:.0f} by the 31st", iw),
                    C["orange"] if over else C["faint"])
            elif series_:
                put(win, y + 3, x, self.spark(series_, min(24, iw)), C[style])
            elif label == "FROM THE CACHE":
                self.meter(win, y + 3, x, min(24, iw), c["cache"], 100, "yellow")
        y += th + 2
        rows = max(len(c["models"]), len(c["deliveries"]))
        ch = max(0, min(5, h - y - rows - len(c["operations"]) - 15 - (len(c["missions"]) + 3 if h >= 40 else 0)))
        if ch >= 3:
            avg = sum(c["daily"]) / len(c["daily"])
            self.head(win, y, 2, w - 4, "Spend a day", f"30 days, ${avg:.2f} on average, ${max(c['daily']):.2f} at most")
            self.chart(win, y + 2, 2, w - 4, ch, [(c["daily"], "accent"), ([avg] * len(c["daily"]), "faint")], 14, "$")
            y += ch + 4
        self.head(win, y, 2, w - 4, "Where it goes", "the month by operation, each block where the last one ends")
        y += 2
        palette = ["accent", "violet", "orange", "yellow", "green", "red", "dim", "fg"]
        y = self.gantt(win, y, 2, w - 4, [(o, v, palette[i % len(palette)], f"${v:>4.0f}")
                                         for i, (o, v) in enumerate(c["operations"])], c["month"])
        y += 2
        cw = (w - 4) // 3
        cw = (w - 4) // 2
        cols = [("BY MODEL", [(f"{m:<7}", v, f"${v:.0f}", f"{n} sessions", "violet") for m, v, n in c["models"]]),
                ("AGAINST APPETITE",
                 [(f"{d} {clip(t, 16):<16}", s_, f"${s_:.1f}/{a:.0f}", "over" if s_ > a else "", "red" if s_ > a else "green")
                  for d, t, s_, a in c["deliveries"]])]
        for k, (title, items) in enumerate(cols):
            x = 2 + k * cw
            put(win, y, x, title, C["fg"] | curses.A_BOLD)
            top = max(v for _, v, _, _, _ in items) if k < 1 else max(a for *_, a in c["deliveries"])
            for i, (name, v, money, note, st) in enumerate(items):
                yy = y + 2 + i
                if yy >= h - 1:
                    break
                put(win, yy, x, clip(name, cw - 1), C["dim"])
                bx = x + len(name) + 1
                text = f"{money} {note}".strip()
                bar = max(1, round(v / top * max(4, cw - len(name) - len(text) - 4)))
                put(win, yy, bx, (G["on"] if not ASCII else "#") * bar, C[st])
                put(win, yy, bx + bar + 1, clip(text, cw - (bx - x) - bar - 2), C["faint"])
        y += rows + 4
        if y + 3 < h:
            self.head(win, y, 2, w - 4, "Most expensive", "missions this month")
            top = max(s for *_, s in c["missions"])
            for i, (mid, title, model, spent) in enumerate(c["missions"][: h - y - 3]):
                yy = y + 2 + i
                put(win, yy, 2, f"{mid}  {clip(title, 26):<26}", C["dim"])
                put(win, yy, 40, f"{G['model']} {model:<7}", C["violet"])
                put(win, yy, 51, f"${spent:>5.2f}", C["fg"])
                self.meter(win, yy, 59, max(8, min(30, w - 62)), spent, top, "orange" if spent == top else "accent")

    def signals_overview(self, win):
        h, w = win.getmaxyx()
        y = 6
        self.head(win, y, 2, w - 4, "Rates", f"of your {SAMPLE['messages']} messages to agents in 30 days; lower is better; the scale ranks this project among {SAMPLE['projects']}")
        y += 3
        tw = (w - 4) // len(RATES)
        # a round dial is four columns wide for each row it is tall; it shrinks with the screen
        dw = max(9, min(25, tw - 10))
        rows = max(2, min((dw + 3) // 4, (h - 27) // 2))
        # odd, so the hub sits in the middle of a cell
        dw = min(dw, rows * 4) | 1
        block = 0
        for i, r in enumerate(RATES):
            x = 2 + i * tw
            mid = x + tw // 2
            now = r["now"][-1]
            change = (now - r["before"]) / r["before"] * 100
            title = f"{r['glyph']} {r['name']}"
            put(win, y, mid - len(title) // 2, title, C[r["style"]] | curses.A_BOLD)
            used = self.gauge(win, y + 1, mid - dw // 2, dw, now, r["max"], rows)
            value = f"{now:.1f}%"
            put(win, y + 1 + used, mid - len(value) // 2, value, C["fg"] | curses.A_BOLD)
            trend = f"{'↓' if change < 0 else '↑'} {abs(change):.0f}% on the 30 days before"
            if SAMPLE["messages"] < MIN_SAMPLE:
                trend = "too few messages to compare"
            put(win, y + 2 + used, mid - len(trend) // 2, clip(trend, tw - 2), C["green"] if change < 0 else C["red"])
            put(win, y + used, mid - dw // 2 - 2, "0", C["faint"])
            put(win, y + used, mid - dw // 2 + dw + 1, f"{r['max']}", C["faint"])
            # where this project stands among the others: lower is better, so the left is green
            sw = max(9, min(dw, tw - 16))
            sx = mid - sw // 2
            put(win, y + 3 + used, sx - 5, "best", C["faint"])
            self.meter(win, y + 3 + used, sx, sw, 0, 100, "faint", [(r["pct"], "●" if not ASCII else "o",
                                                                     "green" if r["pct"] < 50 else "orange")])
            put(win, y + 3 + used, sx + sw + 1, f"p{r['pct']}", C["dim"])
            prec, ci = RATE_PRECISION[r["name"]]
            note = f"± {ci:.1f} {G['dot']} precision {prec:.2f}"
            put(win, y + 4 + used, mid - len(note) // 2, clip(note, tw - 2), C["faint"])
            block = 6 + used
        y += block
        y += 1
        ch = max(0, min(8, h - y - 10))
        if ch >= 3:
            self.head(win, y, 2, w - 4, "Trend", "30 days, one line a rate")
            x = w - 4
            for r in reversed(RATES):
                label = f"{G['h'] * 2} {r['name']}"
                x -= len(label) + 2
                put(win, y, x, f" {label} ", C[r["style"]])
            self.chart(win, y + 2, 2, w - 4, ch, [(r["now"], r["style"]) for r in RATES], 12)
            put(win, y + 2 + ch, 9, "30 days ago", C["faint"])
            put(win, y + 2 + ch, w - 8, "today", C["faint"])
            y += ch + 5
        if y + 5 > h:
            return
        self.head(win, y, 2, w - 4, "Measures", "taken by the CLI from its own log, per mission, 12 weeks")
        y += 2
        self.measures(win, y)
        y += 5
        if y + len(RATES_BY_ROLE) + 3 > h:
            return
        self.head(win, y, 2, w - 4, "By role", "the rates by the role of the session the message went to")
        y += 2
        cw = max(14, (w - 22) // len(RATES))
        for i, r in enumerate(RATES):
            put(win, y, 18 + i * cw, f"{r['glyph']} {r['name']}", C[r["style"]])
        for j, (role, sessions, *vals) in enumerate(RATES_BY_ROLE):
            yy = y + 1 + j
            put(win, yy, 2, clip(f"{role} ({sessions})", 15), C["dim"])
            for i, (r, v) in enumerate(zip(RATES, vals)):
                bar = max(4, cw - 10)
                self.meter(win, yy, 18 + i * cw, bar, v, r["max"], r["style"])
                put(win, yy, 19 + i * cw + bar, f"{v:.1f}%", C["fg"] if v >= r["now"][-1] else C["faint"])

    def measures(self, win, y):
        h, w = win.getmaxyx()
        mw_ = (w - 4) // len(MEASURES)
        for i, m in enumerate(MEASURES):
            x = 2 + i * mw_
            first, last = m["now"][0], m["now"][-1]
            better = (last < first) == (m["better"] == "down")
            put(win, y, x, clip(m["name"], mw_ - 2), C["dim"])
            put(win, y + 1, x, f"{last:.1f} {m['unit']}".strip(), C["fg"] | curses.A_BOLD)
            if mw_ >= 19:
                put(win, y + 1, x + 10, f"{'↓' if last < first else '↑'} {abs(last - first) / first * 100:.0f}%",
                    C["green"] if better else C["red"])
            put(win, y + 2, x, self.spark(m["now"], min(24, mw_ - 3)), C["green"] if better else C["orange"])

    def columns(self, win, y, x, ch, values, style, labels, fmt="{:.0f}", width=0):
        """Weekly columns in eighths of a row, the last one in green, a label every third week."""
        top = max(values) or 1
        bar_w = 3 if width >= 5 + len(values) * 4 else 2
        ramp = " ▁▂▃▄▅▆▇█" if not ASCII else " .:-=+*##"
        put(win, y, x, fmt.format(top), C["faint"])
        for i, v in enumerate(values):
            eighths = round(v / top * ch * 8)
            cx = x + 5 + i * (bar_w + 1)
            for row in range(ch):
                fill = max(0, min(8, eighths - (ch - 1 - row) * 8))
                st = C["green" if i == len(values) - 1 else style]
                if fill == 8 and not ASCII:  # a full cell as a coloured space, so the column has no seams
                    put(win, y + row, cx, " " * bar_w, st | curses.A_REVERSE)
                else:
                    put(win, y + row, cx, ramp[fill] * bar_w, st)
            if i % 3 == 0 or i == len(values) - 1:
                put(win, y + ch, cx, labels[i], C["faint"])
        return 5 + len(values) * (bar_w + 1)

    def health_production(self, win):
        """The factory as a production line: where the missions are, what each station lets
        through at the first try, how fast it produces, when it works, and what stops it."""
        h, w = win.getmaxyx()
        y = 6
        self.head(win, y, 2, w - 4, "The line", "30 days: the median time at each station and the share it lets through at the first try")
        y += 2
        neck = max(range(1, len(STATIONS)), key=lambda i: STATIONS[i][3])
        n = len(STATIONS) + 1
        bw = (w - 4 - 3 * (n - 1)) // n
        def yield_style(p):
            return "green" if p >= 95 else "yellow" if p >= 80 else "red"
        if bw >= 14:
            for i, (name, wip, yld, med, st, note) in enumerate(STATIONS + [("Merged", MERGED_30D, None, 0, "green", "")]):
                x = 2 + i * (bw + 3)
                merged = name == "Merged"
                # a macro view: what each station does over 30 days, not what is at it now. No
                # frame: the stations read as columns, joined by the line on their name's row.
                hot = C["orange"] if i == neck else C["fg"]
                put(win, y, x, name, hot | curses.A_BOLD)
                if i < n - 1:
                    run = bw + 3 - len(name) - 3
                    put(win, y, x + len(name) + 1, G["h"] * max(1, run) + (G["arrow"] if not ASCII else ">"), C["faint"])
                if merged:
                    put(win, y + 1, x, str(MERGED_30D), C["green"] | curses.A_BOLD)
                    put(win, y + 1, x + 1 + len(str(MERGED_30D)), "in 30 days", C["faint"])
                    put(win, y + 2, x, clip(f"of {STARTED_30D} started", bw), C["faint"])
                else:
                    put(win, y + 1, x, f"{med} min", C[st] | curses.A_BOLD)
                    put(win, y + 1, x + 1 + len(f"{med} min"), "median", C["faint"])
                    row = 2
                    if yld is not None:
                        put(win, y + 2, x, f"{yld}%", C[yield_style(yld)] | curses.A_BOLD)
                        put(win, y + 2, x + 1 + len(f"{yld}%"), "1st try", C["faint"])
                        row = 3
                    put(win, y + row, x, clip("bottleneck" if i == neck else note, bw), C["orange"] if i == neck else C["faint"])
            y += 5
        else:
            for i, (name, wip, yld, med, st, note) in enumerate(STATIONS):
                put(win, y, 2, f"{name:<10}", C["orange"] if i == neck else C["dim"])
                if yld is not None:
                    put(win, y, 21, f"{yld}%", C[yield_style(yld)])
                put(win, y, 27, clip(f"{med} min" + ("  bottleneck" if i == neck else ""), w - 29),
                    C["orange"] if i == neck else C["faint"])
                y += 1
            y += 1
        fpy = CLEAN_30D / STARTED_30D * 100
        chain = " × ".join(f"{name.lower()} {yld}%" for name, _, yld, *_ in STATIONS if yld is not None)
        put(win, y, 2, f"{fpy:.0f}%", C[yield_style(fpy)] | curses.A_BOLD)
        put(win, y, 7, clip(f"first pass yield: {CLEAN_30D} of {STARTED_30D} missions merged without going back "
                            f"({chain})", w - 9), C["dim"])
        y += 3
        if y + 9 > h:
            return
        # output and lead time side by side when there is room, one under the other otherwise
        weeks = [f"w{i - 11}" if i < 11 else "now" for i in range(12)]
        cw = (w - 8) // 2
        side = cw >= 5 + len(THROUGHPUT) * 3
        cw = cw if side else w - 4
        avg = sum(THROUGHPUT[-4:]) / 4
        self.head(win, y, 2, cw, "Output", f"missions merged a week, {avg:.1f} over the last 4")
        self.columns(win, y + 2, 2, 5, THROUGHPUT, "accent", weeks, width=cw)
        ax, ay = (2 + cw + 4, y) if side else (2, y + 10)
        if ay + 9 > h:
            return
        self.head(win, ay, ax, cw, "Lead time", f"hours from ready to merged, {LEAD_TIME[-1]:.1f} this week")
        self.columns(win, ay + 2, ax, 5, LEAD_TIME, "violet", weeks, "{:.0f}h", width=cw)
        y = ay + 10
        # a year of sessions as GitHub draws contributions: one square a day, weeks in columns.
        # With room, a square is three cells wide, one row tall, with a blank row between days.
        tall = not ASCII and h - y >= 7 * 2 + 6 + len(STOPPAGES) + 6
        rows_a_day = 2 if tall else 1
        cell = 3 if tall else 2
        if y + 7 * rows_a_day + 5 > h:
            return
        weeks_n = min(len(ACTIVITY[0]), (w - 8) // (cell + 1))
        self.head(win, y, 2, w - 4, "Activity", f"sessions a day, the last {weeks_n} weeks")
        y += 2
        top = max(max(row) for row in ACTIVITY) or 1
        def level(k):
            """An empty day in dark grey, then four steps of the theme's accent."""
            return C[f"h{k}"] | (curses.A_BOLD if k == 4 and not RICH[0] else 0)

        first = len(ACTIVITY[0]) - weeks_n
        for d, row in enumerate(ACTIVITY):
            if d % 2 == 0:
                put(win, y + d * rows_a_day, 2, "MTWTFSS"[d], C["faint"])
            for k, v in enumerate(row[first:]):
                lvl = 0 if v <= 0 else min(4, 1 + int(v / top * 3.999))
                x = 4 + k * (cell + 1)
                if ASCII:
                    put(win, y + d, x, " -+*#"[lvl] * cell if lvl else "_" * cell, level(lvl))
                    continue
                # spaces on a coloured background: a block glyph shows seams in many terminals
                put(win, y + d * rows_a_day, x, " " * cell, level(lvl) | curses.A_REVERSE)
        sq = (" " * cell) if not ASCII else None
        y += 7 * rows_a_day + (0 if tall else 1)
        put(win, y, 4, "less", C["faint"])
        for k in range(5):
            put(win, y, 9 + k * (cell + 1), sq or ("_" if k == 0 else " -+*#"[k]) * cell, level(k) | (curses.A_REVERSE if sq else 0))
        put(win, y, 10 + 5 * (cell + 1), "more", C["faint"])
        put(win, y, 18 + 5 * (cell + 1), clip("the weekends are the factory alone", w - 30 - 5 * cell), C["faint"])
        y += 3
        if y + len(STOPPAGES) + 3 > h:
            return
        lost = sum(hrs for *_, hrs in STOPPAGES)
        self.head(win, y, 2, w - 4, "Stoppages", f"what stopped a mission in 30 days, {lost:.0f} hours in all")
        y += 2
        top = max(hrs for *_, hrs in STOPPAGES)
        lw = max(len(name) for name, *_ in STOPPAGES) + 2
        bw2 = max(10, min(40, w - lw - 30))
        for name, times, hrs in STOPPAGES:
            if y >= h - 1:
                return
            put(win, y, 2, name, C["dim"])
            self.meter(win, y, 2 + lw, bw2, hrs, top, "orange" if hrs == top else "accent")
            put(win, y, 4 + lw + bw2, f"{hrs:>4.1f} h  {times}x", C["fg"])
            y += 1
        if y + 1 < h:
            put(win, y + 1, 2, clip(f"questions: {ANSWERS['agent']} answered by an agent from the record, {ANSWERS['human']} "
                                    f"by you, {ANSWERS['assumed']} assumed", w - 4), C["faint"])

    def view_sketches(self, win):
        lay = self.layout["sketches"]
        self.topbar(win, "Sketches", [("Board", lay == "board"), ("List", lay == "list")])
        self.view_tabs(win, "sketches")
        if self.is_board("sketches"):
            self.board(win, "sketches", self.COLUMNS["sketches"], self.items("sketches"), self.record_card, 6)
            return
        rows = []
        for x in self.items("sketches"):
            st = SKETCH_STYLE[x["status"]]
            pills = [(G["dot"], "dim", x["kind"]), (G["dot"], st, x["status"])]
            if x["chosen"]:
                pills.append((G["check"], "green", f"chose {x['chosen']}"))
            pills += [(G["arrow"], "accent", link) for link in x["links"][:2]]
            rows.append((G["sketch"], st, x["id"], x["title"], pills, f"{x['age']:>4}"))
        self.list_rows(win, "sketches", rows, top=5)

    # ------------------------------------------------------------ selection
    COLUMNS = {"missions": MISSION_COLUMNS, "sessions": SESSION_COLUMNS, "shaping": PITCH_COLUMNS,
               "sketches": SKETCH_COLUMNS, "bench": BENCH_COLUMNS, "initiatives": INITIATIVE_COLUMNS,
               "deliveries": DELIVERY_COLUMNS, "releases": RELEASE_COLUMNS,
               **{key: TICKET_COLUMNS for key in TICKET_KEYS}}
    BOARD_KIND = {"missions": "mission", "sessions": "session", "shaping": "pitch", "sketches": "sketch",
                  "bench": "bench", "initiatives": "initiative", "deliveries": "delivery", "releases": "release",
                  **{key: "ticket" for key in TICKET_KEYS}}

    def is_board(self, v):
        if v not in self.COLUMNS or self.layout[v] != "board":
            return False
        # a saved view of states off the board (Dropped, Archived) shows as a list
        keys = {k for k, _ in self.COLUMNS[v]}
        return all(i[STATE_FIELD.get(v, "state")] in keys for i in self.items(v))

    def board_items(self, kind):
        key = self.COLUMNS[kind][self.col[kind]][0]
        return [i for i in self.items(kind) if i[STATE_FIELD.get(kind, "state")] == key]

    def selected(self):
        v = self.view
        if v == "home":
            items = inbox()
            return self.ticket_for(items[min(self.row.get("home", 0), len(items) - 1)]) if items else None
        if v == "inbox":
            items = inbox()
            return self.ticket_for(items[min(self.row.get("inbox", 0), len(items) - 1)]) if items else None
        if v in self.COLUMNS:
            if self.is_board(v):
                its = self.board_items(v)
                if not its:
                    return None
                it = its[min(self.row.get((v, self.col[v]), 0), len(its) - 1)]
            else:
                its = self.items(v)
                if not its:
                    return None
                it = its[min(self.row.get(v, 0), len(its) - 1)]
            kind = self.BOARD_KIND[v]
            if kind == "ticket" and it["type"] == "QST":  # a question ticket opens with its route and answer
                kind = "question"
            return {"kind": kind, "obj": it}
        if v in ("decisions", "drives", "deliveries", "research", "releases", "tickets", "initiatives") \
                or v in NOTE_PAGE_TYPE:
            its = self.items(v)
            if not its:
                return None
            kind = {"deliveries": "delivery", "tickets": "ticket", "initiatives": "initiative", "research": "research"}.get(
                v, "ticket" if v in NOTE_PAGE_TYPE else v[:-1])
            obj = its[min(self.row.get(v, 0), len(its) - 1)]
            if kind == "ticket" and obj["type"] == "QST":  # a question ticket opens with its route and answer
                kind = "question"
            return {"kind": kind, "obj": obj}
        if v == "health":
            sec = HEALTH_SECTIONS[self.sig_sec]
            its = OPTIMIZATIONS if sec == "Improvements" else CLUSTERS if sec == "Mailbox" else []
            kind = "optimization" if sec == "Improvements" else "cluster"
            return {"kind": kind, "obj": its[min(self.row.get(v, 0), len(its) - 1)]} if its else None
        if v == "checks":
            return {"kind": "checkrun", "obj": CHECK_RUNS[min(self.row.get(v, 0), len(CHECK_RUNS) - 1)]}
        if v == "bench":
            its = self.items(v)
            return {"kind": "bench", "obj": its[min(self.row.get(v, 0), len(its) - 1)]} if its else None
        if v == "architecture":
            if ARCH_SECTIONS[self.arch_sec] != "Components":
                return None
            return {"kind": "component", "obj": COMPONENTS[min(self.row.get(v, 0), len(COMPONENTS) - 1)]}
        if v == "sketches":
            its = self.items(v)
            return {"kind": "sketch", "obj": its[min(self.row.get(v, 0), len(its) - 1)]} if its else None
        if v == "map":
            rows = [r for r in self.map_rows() if r[0] != "tech"]
            if not rows:
                return None
            kind, obj = rows[min(self.row.get("map", 0), len(rows) - 1)]
            return {"kind": kind, "obj": obj}
        return None

    def ticket_for(self, item):
        kind, iid, _, _, obj = item
        if kind == "question" and "route" not in obj:
            return {"kind": "mission", "obj": obj, "tab": 1}
        if kind == "question":
            return {"kind": "question", "obj": obj}
        return {"kind": kind, "obj": obj}

    def rows_in_view(self):
        v = self.view
        if v in ("home", "inbox"):
            return len(inbox())
        if self.is_board(v):
            return len(self.board_items(v))
        if v in self.views:
            return len(self.items(v))
        if v == "map":
            return len(self.map_rows())
        if v == "health":
            return {"Improvements": len(OPTIMIZATIONS), "Mailbox": len(CLUSTERS)}.get(HEALTH_SECTIONS[self.sig_sec], 0)
        if v == "architecture":
            return len(self.map_rows(ARCH_SECTIONS[self.arch_sec]))
        return {"settings": len(self.settings_rows()), "preferences": len(self.pref_rows()),
                "checks": len(CHECK_RUNS)}.get(v, 0)

    def row_key(self):
        v = self.view
        if self.is_board(v):
            return (v, self.col[v])
        return v

    # ------------------------------------------------------------ tickets (modal)
    def ticket(self, h, w):
        t = self.stack[-1]
        mx, my = (4, 1) if w >= 100 else (1, 0)
        card = curses.newwin(h - 2 * my, w - 2 * mx, my, mx)
        card.erase()
        frame(card, C["accent"])
        ch, cw = card.getmaxyx()
        inner = card.derwin(ch - 2, cw - 4, 1, 2)
        getattr(self, "ticket_" + t["kind"])(inner, t)
        rule(card, 2, C["accent"])
        if self.toast and time.time() - self.toast[1] < 4:
            put(inner, ch - 4, 2, self.toast[0], C["accent"])
        card.noutrefresh()

    def crumb(self, win, parts, glyph, gs):
        h, w = win.getmaxyx()
        x = 1
        put(win, 0, x, PROJECT, C["dim"])
        x += len(PROJECT) + 1
        for p in parts[:-1]:
            put(win, 0, x, G["arrow"], C["faint"])
            put(win, 0, x + 2, p, C["dim"])
            x += len(p) + 3
        put(win, 0, x, G["arrow"], C["faint"])
        put(win, 0, x + 2, glyph, C[gs])
        put(win, 0, x + 4, clip(parts[-1], w - x - 16), C["fg"])
        put(win, 0, w - 10, "esc close", C["faint"])

    def two_columns(self, win):
        h, w = win.getmaxyx()
        side = 38 if w >= 110 else 0
        return h, w, side, (w - side - 6) if side else (w - 4)

    def ticket_mission(self, win, t):
        m = t["obj"]
        h, w, side, mw = self.two_columns(win)
        g, gs = mmark(m)
        self.crumb(win, ["Missions", f"{m['id']}  {m['title']}"], g, gs)
        put(win, 3, 2, g, C[gs])
        put(win, 3, 4, clip(m["title"], mw - 2), C["fg"] | curses.A_BOLD)
        names = self.mission_tabs(m)
        tabs(win, 5, 2, names, t.get("tab", 0))
        body = win.derwin(h - 9, mw, 7, 2)
        getattr(self, "mtab_" + names[t.get("tab", 0)].lower())(body, m, t)
        if side:
            self.mission_side(win, m, w - side - 1, side)
        keys = [("⏎", "send"), ("esc", "cancel")] if self.input is not None else \
            ([("v", "approve"), ("c", "request changes")] if m["state"] == "human" else []) + \
            [("tab", "next tab"), ("↑↓", "select"), ("⏎", "open"), ("a", "answer"), ("h", "hold"), ("x", "abandon"), ("esc", "close")]
        keys_line(win, h - 1, 2, keys)

    @staticmethod
    def mission_tabs(m):
        return ["Overview", "Activity", "Sessions", "Live", "Drive"] + (["PR"] if m["id"] in PULLS else []) + \
            (["Checks"] if checks_of(m["id"]) else []) + \
            (["Outcome"] if m.get("outcome") else [])

    def mtab_pr(self, win, m, t):
        """The pull request minifactory opened: the text it wrote, and where it stands."""
        h, w = win.getmaxyx()
        pr = PULLS[m["id"]]
        st = {"open": "green", "merged": "violet", "closed": "red"}[pr["state"]]
        put(win, 0, 0, G["merge"], C[st])
        put(win, 0, 2, clip(f"#{pr['number']} {pr['title']}", w - 3), C["fg"] | curses.A_BOLD)
        put(win, 1, 2, clip(f"{pr['state']} {G['dot']} {', '.join(pr['labels'])} {G['dot']} review: {pr['review']}",
                            w - 3), C["dim"])
        y = 3
        for line in pr["body"]:
            for part in textwrap.wrap(line, w - 3) or [""]:
                if y >= h - 1:
                    return
                put(win, y, 2, part, C["fg"])
                y += 1

    def mtab_checks(self, win, m, t):
        """The runs of the mission's pull request; only the one at its head counts."""
        h, w = win.getmaxyx()
        runs = checks_of(m["id"])
        sel = t.get("sel", 0) % len(runs)
        for i, r in enumerate(runs[: h - 1]):
            g, gs = cmark(r["state"])
            on = i == sel
            if on:
                put(win, i, 0, " " * (w - 1), C["sel"])
            put(win, i, 1, g, C["sel"] if on else C[gs])
            put(win, i, 3, f"{r['id']:<5} {r['state']:<9} {r['head']}  {rdur(r):>6}", C["sel"] if on else C["fg"])
            strip = "".join(cmark(j["state"])[0] for j in r["jobs"])
            put(win, i, 35, strip, C["sel"] if on else C["dim"])
            put(win, i, 37 + len(strip), clip(r["then"], w - 39 - len(strip)), C["sel"] if on else C["faint"])
        t["flat"] = runs

    def mtab_outcome(self, win, m, t):
        """The evidence of the outcome, newest commit first; evidence at an older commit does not count."""
        h, w = win.getmaxyx()
        o = m["outcome"]
        put(win, 0, 0, clip(o["sentence"], w - 1), C["fg"] | curses.A_BOLD)
        put(win, 1, 0, clip(f"Outcome review: {o['why']}", w - 1), C["accent"] if m["state"] == "human" else C["dim"])
        y, x, row_h = 3, 0, 0
        for kind, title, commit, current, lines in o["evidence"]:
            cw = min(w - 1, max(30, max(len(line) for line in lines) + 6))
            if x + cw > w:
                x, y = 0, y + row_h
                row_h = 0
            bh = len(lines) + 4
            if y + bh > h:
                put(win, h - 1, 0, "more evidence below: the full view shows it", C["faint"])
                break
            style = C["faint"] if not current else (C["accent"] if kind == "frame" else C["violet"])
            card = box(win, y, x, bh, cw, style, f"{kind} {G['dot']} {commit}" + ("" if current else " (older)"))
            put(card, 1, 2, clip(title, cw - 4), C["dim"])
            for j, line in enumerate(lines):
                put(card, 2 + j, 2, clip(line, cw - 4), C["fg"] if current else C["faint"])
            x += cw + 1
            row_h = max(row_h, bh)

    def mtab_overview(self, win, m, t):
        h, w = win.getmaxyx()
        y = 0
        if m.get("outcome"):
            put(win, y, 0, G["outcome"], C["accent"])
            put(win, y, 2, clip(m["outcome"]["sentence"], w - 3), C["fg"] | curses.A_BOLD)
            y += 2
        for line in textwrap.wrap(m["body"], w - 2):
            put(win, y, 0, line, C["fg"])
            y += 1
        y += 1
        put(win, y, 0, "Done when", C["fg"] | curses.A_BOLD)
        y += 1
        for mid, done, title in m["milestones"]:
            put(win, y, 0, G["boxed"] if done else G["box"], C["green"] if done else C["dim"])
            bx = len(G["box"]) + 1
            put(win, y, bx, title, C["dim"] if done else C["fg"])
            put(win, y, bx + len(title) + 1, mid, C["faint"])
            y += 1
        if MISSION_DELTA.get(m["id"]):
            y += 1
            put(win, y, 0, "Product", C["fg"] | curses.A_BOLD)
            y += 1
            for k, fid in MISSION_DELTA[m["id"]]:
                f = feature(fid)
                put(win, y, 0, f"{k} {fid}", C["accent"])
                put(win, y, 12, clip(f"{f['title']} {G['dot']} {f['status']}", w - 14), C["dim"])
                y += 1
        if m.get("fixes"):
            y += 1
            put(win, y, 0, m.get("round", "fix round").capitalize(), C["fg"] | curses.A_BOLD)
            y += 1
            for fid, done, title in m["fixes"]:
                put(win, y, 0, G["boxed"] if done else G["box"], C["green"] if done else C["dim"])
                bx = len(G["box"]) + 1
                put(win, y, bx, clip(title, w - 14), C["fg"])
                put(win, y, bx + min(len(title), w - 14) + 1, fid, C["faint"])
                y += 1

    def events(self, m):
        out = [(G["draft"], "dim", "human created the mission", "1h")]
        if m["state"] != "draft":
            out.append((G["ready"], "dim", "human validated it", "58m"))
        for s in reversed(sessions_of(m["id"])):
            g, gs = smark(s)
            text = f"{s['role']} {s['id']} " + ("started" if s["state"] == "running" else f"ended: {s['how']} after {s['dur']}")
            out.append((g, gs, text, ""))
            if m["id"] == "MIS-0008" and s["id"] == "SES-0022":
                out.append((G["done"], "green", "reviewer: valid at round 0", ""))
                out.append((G["fail"], "red", "merge conflicted in src/lib.rs: merge round 1 opened", ""))
        if m.get("needs", "").startswith("QST"):
            out.append((G["needs"], "accent", f"coder asked {m['needs']}: {QUESTIONS[m['needs']][1]}", "3m"))
        if m.get("held"):
            out.append((G["held"], "orange", "held: " + m["held"], "40m"))
        if m["state"] == "done":
            out.append((G["done"], "green", f"merged into {BRANCH} at {m['hash']}", m["age"]))
        return out

    def mtab_activity(self, win, m, t):
        h, w = win.getmaxyx()
        y = 0
        for g, gs, text, age in self.events(m):
            if y >= h - 5:
                break
            put(win, y, 1, g, C[gs])
            line = clip(text, w - 14)
            put(win, y, 4, line, C["dim"])
            if age:
                put(win, y, 5 + len(line), f"{G['dot']} {age}", C["faint"])
            y += 1
        q = m.get("needs", "")
        if q.startswith("QST"):
            active = self.input is not None
            st = C["accent"] if active else C["faint"]
            b = box(win, h - 4, 0, 3, w, st)
            text = (self.input + ("▏" if not ASCII else "_")) if active else f"Answer {q}…   (a)"
            put(b, 1, 2, clip(text, w - 6), C["fg"] if active else C["faint"])

    def mtab_sessions(self, win, m, t):
        """A mini kanban of the mission's sessions; ↑↓ selects, ⏎ opens one."""
        h, w = win.getmaxyx()
        ss = sessions_of(m["id"])
        if not ss:
            put(win, 0, 0, "No session yet.", C["dim"])
            return
        sel = t.get("sel", 0) % len(ss)
        cols = [c for c in SESSION_COLUMNS if any(s["state"] == c[0] for s in ss)]
        cw = max(18, w // len(cols))
        flat = []
        for ci, (key, name) in enumerate(cols):
            x = ci * cw
            its = [s for s in ss if s["state"] == key]
            g = smark({"state": key})[0]
            put(win, 0, x, f"{g} {name}", C["dim"])
            put(win, 0, x + len(name) + 3, str(len(its)), C["faint"])
            y = 2
            for s in its:
                on = len(flat) == sel
                flat.append(s)
                card = box(win, y, x, 4, cw - 1, C["accent"] if on else C["faint"])
                g, gs = smark(s)
                put(card, 1, 2, g, C[gs])
                put(card, 1, 4, f"{s['role']:<9}{s['id']}", C["fg"] | (curses.A_BOLD if on else 0))
                put(card, 2, 4, clip(f"{s['how'] or 'running'} {G['dot']} {sdur(s)}", cw - 8), C["faint"])
                y += 4
        t["flat"] = flat

    def mtab_drive(self, win, m, t):
        d = next((d for d in DRIVES if d["mission"] == m["id"]), None)
        if not d:
            put(win, 0, 0, "This mission's drive has no saved content yet.", C["dim"])
            return
        put(win, 0, 0, f"{d['id']} {G['dot']} head {d['head']} {G['dot']} ⏎ opens the drive", C["faint"])
        self.browse(win.derwin(win.getmaxyx()[0] - 2, win.getmaxyx()[1], 2, 0), d, t)

    def mtab_live(self, win, m, t):
        h, w = win.getmaxyx()
        s = live_of(m["id"])
        if not s:
            put(win, 0, 0, "No session is running for this mission.", C["dim"])
            return
        self.log(win, s, 0)

    def log(self, win, s, y0):
        h, w = win.getmaxyx()
        g, gs = smark(s)
        put(win, y0, 0, g, C[gs])
        put(win, y0, 2, f"{s['id']} {G['dot']} {s['role']} {G['dot']} {s['how'] or 'running'} {G['dot']} {sdur(s)}", C["dim"])
        lines = s["log"]
        if s["state"] == "running":
            lines = lines[: 1 + int(time.time() - NOW) // 2 % len(lines)]
        room = h - y0 - 2
        for i, line in enumerate(lines[-room:]):
            put(win, y0 + 2 + i, 0, f"{i + 1 + max(0, len(lines) - room):>3}", C["faint"])
            put(win, y0 + 2 + i, 5, clip(line, w - 6), C["fg"])

    def mission_side(self, win, m, x, w):
        g, gs = mmark(m)
        label = {"draft": "Draft", "ready": "Ready", "running": "In progress", "checks": "Checks", "review": "In review",
                 "human": "Human: " + m.get("gate", ""), "done": "Done"}[m["state"]]
        rows = [(g, gs, label + (" · held" if m.get("held") else ""), "fg")]
        if m.get("needs"):
            rows.append((G["needs"], "accent", "Waits on you", "accent"))
        rows += [(bars(m["diff"]), "dim", m["diff"].capitalize(), "fg"),
                 (G["model"], "violet", m.get("model", "sonnet"), "fg")]
        if m.get("round"):
            rows.append((G["dot"], "violet", m["round"], "violet"))
        if m.get("hash"):
            rows.append((G["check"], "green", f"merged {m['hash']}", "fg"))
        ini = delivery_of(m["id"])
        if ini:
            rows.append((G["delivery"], DELIVERY_STYLE[ini["state"]][1], ini["title"], "fg"))
        if ini:
            kind, srcs = ini["origin"]
            if srcs:
                rows.append((G["pitch"] if kind == "pitch" else G["arrow"], "dim", f"from {', '.join(srcs[:2])}", "fg"))
        if m.get("closes"):
            rows.append((G["check"], "dim", f"closes {', '.join(m['closes'])}", "fg"))
        runs = checks_of(m["id"])
        if runs:
            g_, gs_ = cmark(runs[0]["state"])
            rows.append((g_, gs_, f"PR #{runs[0]['pr']} {G['dot']} checks {runs[0]['state']}", "fg"))
        rel = release_of(m["id"])
        if rel:
            rows.append((G["release"], RELEASE_STYLE[rel["state"]], f"release {rel['id']}", "fg"))
        drv = next((d for d in DRIVES if d["mission"] == m["id"]), None)
        if drv:
            rows.append((G["drive"], "dim", f"{drv['id']} {G['dot']} {len(drv['files'])} files", "fg"))
        if m.get("outcome"):
            rows.append((G["outcome"], "accent", "outcome review on", "fg"))
        y = 3
        y += properties(win, y, x, w, rows) + 1
        if m.get("sketches"):
            y += properties(win, y, x, w, [(G["sketch"], "accent", f"{wid} {sketch(wid)['title']}", "dim")
                                           for wid in m["sketches"]], "Resources") + 1
        y += properties(win, y, x, w, [(G["file"], "faint", f, "dim") for f in m["touches"]], "Touches") + 1
        properties(win, y, x, w, [(G["decision"], "accent", "DEC-0001 std-only Rust library", "dim")], "Decided")

    def ticket_session(self, win, t):
        s = t["obj"]
        h, w, side, mw = self.two_columns(win)
        g, gs = smark(s)
        self.crumb(win, ["Sessions", f"{s['id']}  {s['role']} of {s['mission']}"], g, gs)
        put(win, 3, 2, g, C[gs])
        put(win, 3, 4, f"{s['role'].capitalize()} of {s['mission']}", C["fg"] | curses.A_BOLD)
        names = ["Log", "Context", "Info"]
        tabs(win, 5, 2, names, t.get("tab", 0))
        body = win.derwin(h - 9, mw, 7, 2)
        if t.get("tab", 0) == 0:
            self.log(body, s, 0)
        elif t.get("tab", 0) == 1:
            ctx = t.setdefault("ctx", context_of(s))
            put(body, 0, 0, f"brief {ctx['head']} {G['dot']} {len(ctx['files'])} files in .minifactory/ "
                            f"{G['dot']} read-only but drive/", C["faint"])
            self.browse(body.derwin(body.getmaxyx()[0] - 2, mw, 2, 0), ctx, t)
        else:
            m = mission(s["mission"])
            put(body, 0, 0, f"Mission {m['id']}  {m['title']}", C["fg"])
            put(body, 2, 0, "This session ran in the mission's worktree, .minifactory/worktrees/" + m["id"], C["dim"])
            put(body, 3, 0, f"Its log is kept on refs/minifactory/logs/{s['id']} once it ends.", C["dim"])
        if side:
            rows = [(g, gs, s["state"].capitalize(), "fg"), (G["session"], "dim", s["role"], "fg"),
                    (G["running"], "dim", s["mission"], "fg"), (G["model"], "violet", s["model"], "fg"),
                    (G["host"], "dim", s["host"], "fg"), (G["clock"], "dim", sdur(s) or "-", "fg")]
            if s["how"]:
                rows.append((G["dot"], "dim", s["how"], "fg"))
            properties(win, 3, w - side - 1, side, rows)
        keys_line(win, h - 1, 2, [("tab", "next tab"), ("esc", "back")])

    # ------------------------------------------------------------ drive browsing
    @staticmethod
    def tree(files, shut):
        """Visible nodes of a drive's files: (path, name, is_dir, depth), folders first."""
        dirs, out = set(), []
        for path in files:
            parts = path.split("/")
            for i in range(1, len(parts)):
                dirs.add("/".join(parts[:i]))

        def walk(prefix, depth):
            kids = sorted({p[len(prefix):].split("/")[0] for p in list(files) + list(dirs)
                           if p.startswith(prefix) and p != prefix.rstrip("/")})
            for name in sorted(kids, key=lambda k: (prefix + k not in dirs, k)):
                path = prefix + name
                if path in dirs:
                    out.append((path, name, True, depth))
                    if path not in shut:
                        walk(path + "/", depth + 1)
                elif path in files:
                    out.append((path, name, False, depth))
        walk("", 0)
        return out

    def browse(self, win, d, t):
        """A file tree on the left, the selected file on the right."""
        h, w = win.getmaxyx()
        if d["state"] == "cleaned":
            put(win, 0, 0, f"{d['id']} was cleaned when its mission closed: only its history is kept.", C["dim"])
            return
        shut = t.setdefault("shut", set())
        nodes = self.tree(d["files"], shut)
        t["nodes"] = nodes
        if not nodes:
            put(win, 0, 0, "Empty drive.", C["dim"])
            return
        sel = min(t.get("sel", 0), len(nodes) - 1)
        t["sel"] = sel
        # one frame around the explorer and the file, as an editor's window: the tree, a
        # divider, the file; the names in the top border, where the file was saved in the bottom
        frame(win, C["faint"])
        tw = min(36, w // 3)
        put(win, 0, tw, "┬" if not ASCII else "+", C["faint"])
        put(win, h - 1, tw, "┴" if not ASCII else "+", C["faint"])
        for y in range(1, h - 1):
            put(win, y, tw, G["v"], C["faint"])
        put(win, 0, 2, " Explorer ", C["dim"])
        rows = h - 2
        top = max(0, sel - rows + 1)
        for i, (path, name, is_dir, depth) in enumerate(nodes[top: top + rows]):
            on = i + top == sel
            y = 1 + i
            if on:
                put(win, y, 1, " " * (tw - 1), C["sel"])
            x = 2 + depth * 2
            if is_dir:
                put(win, y, x, G["dir_shut"] if path in shut else G["dir_open"], C["dim"] if not on else C["sel"])
                put(win, y, x + 2, clip(name + "/", tw - x - 3), (C["fg"] | curses.A_BOLD) if not on else C["sel"])
            else:
                put(win, y, x, G["file"], C["faint"] if not on else C["sel"])
                put(win, y, x + 2, clip(name, tw - x - 3), C["fg"] if not on else C["sel"])
        path, name, is_dir, _ = nodes[sel]
        px, pw = tw + 2, w - tw - 4
        if is_dir:
            n = sum(1 for f in d["files"] if f.startswith(path + "/"))
            put(win, 0, px, clip(f" {path}/ ", pw), C["fg"] | curses.A_BOLD)
            put(win, 1, px, f"{n} file{'s' if n != 1 else ''}  {G['dot']}  ⏎ fold", C["faint"])
            return
        lines = d["files"][path]
        put(win, 0, px, clip(f" {path} ", pw), C["fg"] | curses.A_BOLD)
        foot = f" {len(lines)} lines {G['dot']} saved at {d['head']} by {d['saves'][0][1]} "
        put(win, h - 1, max(px, w - 2 - len(foot)), clip(foot, pw), C["faint"])
        for i, line in enumerate(lines[: h - 2]):
            put(win, 1 + i, px, f"{i + 1:>3}", C["faint"])
            put(win, 1 + i, px + 5, clip(line, pw - 6), C["fg"])

    def ticket_question(self, win, t):
        q = t["obj"]
        h, w, side, mw = self.two_columns(win)
        open_ = q["state"] == "open"
        st = QUESTION_STYLE[q["state"]]
        g = {"open": G["wait"], "answered": G["check"], "assumed": G["dot"]}[q["state"]]
        self.crumb(win, ["Tickets", "Questions", f"{q['id']}  {q['title']}"], g, st)
        put(win, 3, 2, g, C[st])
        put(win, 3, 4, clip(q["title"], mw - 2), C["fg"] | curses.A_BOLD)
        y = self.paragraph(win, 5, 2, mw, None, [q["body"]])
        put(win, y, 2, "Route", C["fg"] | curses.A_BOLD)
        y += 1
        put(win, y, 4, f"{q['asked_by']} asked", C["dim"])
        y += 1
        for who, what in q["route"]:
            put(win, y, 4, clip(f"{G['arrow']} {who}: {what}", mw - 6), C["accent"] if who == "human" and open_ else C["dim"])
            y += 1
        y += 1
        if open_:
            active = self.input is not None
            b = box(win, y, 2, 3, mw - 2, C["accent"] if active else C["faint"])
            text = (self.input + ("▏" if not ASCII else "_")) if active else f"Answer {q['id']}…   (a)"
            put(b, 1, 2, clip(text, mw - 8), C["fg"] if active else C["faint"])
            y += 4
            if q.get("assume"):
                y = self.paragraph(win, y, 2, mw, "If unanswered", [q["assume"]], "dim")
            if y < h - 4:  # on a short screen the list would run under the keys
                self.paragraph(win, y, 2, mw, "Closing it asks where the answer goes, so the next one knows",
                               ["local to the mission", "a decision", "a term, a feature (Product)",
                                "a convention, a pitfall (Architecture)", "a ticket (work to do)"], "dim",
                               bullet=G["dot"])
        else:
            if q["answer"]:
                y = self.paragraph(win, y, 2, mw, "Answer", [q["answer"]], "green")
            elif q.get("assume"):
                y = self.paragraph(win, y, 2, mw, "Assumed, as nobody answered", [q["assume"]], "yellow")
            kind, what = q["became"]
            self.paragraph(win, y, 2, mw, "Became", [f"{kind}: {what}"], "accent", bullet=G["arrow"])
        if side:
            m = mission(q["mission"])
            rows = [(g, st, q["state"].capitalize(), "fg"),
                    (mmark(m)[0], mmark(m)[1], f"{m['id']}  {m['title']}", "fg"),
                    (G["session"], "dim", q["session"], "fg"), (G["clock"], "dim", f"{q['age']} ago", "fg")]
            rows.append((G["needs"], "accent", "blocking", "accent") if q.get("blocking", True)
                        else (G["dot"], "dim", "not blocking", "dim"))
            properties(win, 3, w - side - 1, side, rows)
        keys = [("⏎", "send"), ("esc", "cancel")] if self.input is not None else \
            ([("a", "answer"), ("esc", "close")] if open_ else
             ([("c", "contradict the assumption")] if q["state"] == "assumed" else []) + [("esc", "close")])
        keys_line(win, h - 1, 2, keys)

    def ticket_ticket(self, win, t):
        k = t["obj"]
        h, w, side, mw = self.two_columns(win)
        name, ts = TICKET_TYPES[k["type"]]
        st = k["status"]
        self.crumb(win, ["Tickets", name, f"{k['id']}  {k['title']}"], TICKET_GLYPH[st], TICKET_STYLE[st])
        put(win, 3, 2, TICKET_GLYPH[st], C[TICKET_STYLE[st]])
        put(win, 3, 4, clip(k["title"], mw - 2), C["fg"] | curses.A_BOLD)
        strip = ["triage", "backlog", "planned", "in progress", "done"]
        x = 2
        for s_ in strip:
            on = s_ == st
            put(win, 5, x, f" {s_} ", (C["sel"] | curses.A_BOLD) if on else C["faint"])
            x += len(s_) + 3
        y = 7
        m = closer_of(k["id"])
        if m:
            y = self.paragraph(win, y, 2, mw, "Closed by", [f"{m['id']}  {m['title']}  ({m['state']})",
                                                              "planned, in progress and done follow this mission"],
                               "fg", bullet=G["arrow"])
        elif st == "triage":
            y = self.paragraph(win, y, 2, mw, None, ["Written by an agent: it waits to be triaged, by you or the "
                                                      "steward, as the gate policy says."], "dim")
        elif st == "shaping":
            y = self.paragraph(win, y, 2, mw, None, ["A request answered by a pitch: it follows the pitch, then "
                                                      "the delivery the bet creates."], "dim")
        elif st == "backlog":
            y = self.paragraph(win, y, 2, mw, None, ["Three ways on: a mission that closes it (small), a delivery "
                                                      "the steward gathers (deep), or a pitch (a product request)."],
                               "dim")
        if k.get("why"):
            y = self.paragraph(win, y, 2, mw, "Won't do", [k["why"]], "dim")
        if k["links"]:
            self.paragraph(win, y, 2, mw, "Links", k["links"], "dim", bullet=G["arrow"])
        if side:
            rows = [(G["dot"], ts, name, "fg"), (TICKET_GLYPH[st], TICKET_STYLE[st], st, "fg"),
                    (G["dot"], {"urgent": "red", "high": "orange"}.get(k["priority"], "dim"), f"{k['priority']} priority", "fg")]
            rows += [(G["dot"], "dim", p, "fg") for p in k["props"]]
            rows += [(G["user"], "dim", k["source"], "fg"), (G["clock"], "dim", f"{k['age']} ago", "fg")]
            dl = next((d for d in DELIVERIES if k["id"] in d["origin"][1]), None)
            if dl:
                rows.append((G["delivery"], "yellow", f"in {dl['id']}", "fg"))
            properties(win, 3, w - side - 1, side, rows)
        keys = {"triage": [("v", "accept to backlog"), ("x", "won't do")],
                "backlog": [("l", "write a mission that closes it"), ("x", "won't do")]}.get(st, [])
        keys_line(win, h - 1, 2, keys + [("esc", "close")])

    def ticket_initiative(self, win, t):
        o = t["obj"]
        h, w, side, mw = self.two_columns(win)
        st = INITIATIVE_STYLE[o["state"]]
        g = INITIATIVE_GLYPH[o["state"]]
        self.crumb(win, ["Initiatives", f"{o['id']}  {o['title']}"], g, st)
        put(win, 3, 2, g, C[st])
        # the life line: a decision plans it, the human starts it, a review closes it
        x = 2
        for i, (key, name) in enumerate(INITIATIVE_COLUMNS):
            on = key == o["state"]
            put(win, 4, x, f" {name} ", (C["sel"] | curses.A_BOLD) if on else C["faint"])
            x += len(name) + 3
        put(win, 3, 4, clip(o["title"], mw - 2), C["fg"] | curses.A_BOLD)
        y = self.paragraph(win, 6, 2, mw, None, [o["why"]])
        frac = ini_frac(o)
        bw = max(10, min(40, mw - 30))
        kk = round(frac * bw)
        put(win, y, 2, "Measure", C["fg"] | curses.A_BOLD)
        put(win, y + 1, 2, G["on"] * kk + G["off"] * (bw - kk), C["green"] if frac >= 1 else C["accent"])
        put(win, y + 1, 4 + bw, f"{o['now']}{o['unit']} / {o['target']}{o['unit']}  {o['measure']}", C["fg"])
        put(win, y + 2, 2, self.spark(o["history"], bw), C[st])
        y += 4
        pts = [p for p in PITCHES if p.get("initiative") == o["id"]]
        dls = [d for d in DELIVERIES if d.get("initiative") == o["id"]]
        y = self.paragraph(win, y, 2, mw, "Pitches", [f"{p['id']}  {p['title']}  ({p['state']})" for p in pts] or ["none"],
                           "dim", bullet=G["pitch"])
        self.paragraph(win, y, 2, mw, "Deliveries",
                       [f"{d['id']}  {d['title']}  ({d['state']}, {progress(d)[1]}/{progress(d)[2]})" for d in dls] or ["none"],
                       "dim", bullet=G["delivery"])
        if side:
            rows = [(g, st, o["state"].capitalize(), "fg"), (G["clock"], "dim", o["period"], "fg")]
            plan = next((d for d in DECISIONS if f"plan {o['id']}" in d["authorizes"]), None)
            if plan:
                rows.append((G["decision"], DECISION_STYLE[plan["state"]],
                             f"planned by {plan['id']}" if plan["state"] == "accepted" else f"plan proposed in {plan['id']}",
                             "fg"))
            properties(win, 3, w - side - 1, side, rows)
        keys = {"draft": [("p", "propose its plan: a decision")], "planned": [("s", "start it")],
                "active": [("v", "open its review")], "review": [("v", "achieved")]}.get(o["state"], [])
        if o["state"] not in ("achieved", "dropped"):
            keys.append(("x", "drop it"))
        keys_line(win, h - 1, 2, keys + [("esc", "close")])

    def ticket_delivery(self, win, t):
        ini = t["obj"]
        h, w, side, mw = self.two_columns(win)
        g, gs = DELIVERY_STYLE[ini["state"]]
        self.crumb(win, ["Deliveries", f"{ini['id']}  {ini['title']}"], g, gs)
        put(win, 3, 2, g, C[gs])
        put(win, 3, 4, clip(ini["title"], mw - 2), C["fg"] | curses.A_BOLD)
        # the life line, as an initiative's
        x = 4
        for key, name in DELIVERY_COLUMNS:
            on = key == ini["state"]
            put(win, 4, x, f" {name} ", (C["sel"] | curses.A_BOLD) if on else C["faint"])
            x += len(name) + 3
        tabs(win, 6, 2, ["Overview", "Missions"], t.get("tab", 0))
        body = win.derwin(h - 10, mw, 8, 2)
        ms = [mission(m) for m in ini["missions"]]
        if t.get("tab", 0) == 0:
            y = 0
            for line in textwrap.wrap(ini["body"], mw - 2):
                put(body, y, 0, line, C["fg"])
                y += 1
            y += 1
            bar, done, total = progress(ini, 30)
            put(body, y, 0, "Progress", C["fg"] | curses.A_BOLD)
            put(body, y + 1, 0, bar, C["green"] if done == total else C["accent"])
            put(body, y + 1, 32, f"{done} of {total} missions merged", C["dim"])
            kind, srcs = ini["origin"]
            why = {"pitch": "born from the bet on", "steward": "gathered by the steward from",
                   "human": "opened by the human"}[kind]
            lines = [f"{x}  {(ticket(x) or next((p for p in PITCHES if p['id'] == x), {})).get('title', '')}" for x in srcs]
            self.paragraph(body, y + 3, 0, mw, f"Origin: {why}", lines or ["nothing"], "dim", bullet=G["arrow"])
        else:
            sel = t.get("sel", 0) % max(1, len(ms))
            t["flat"] = ms
            for i, m in enumerate(ms):
                on = i == sel
                if on:
                    put(body, i, 0, " " * (mw - 1), C["sel"])
                mg, mgs = mmark(m)
                put(body, i, 1, mg, C[mgs] if not on else C["sel"])
                put(body, i, 3, m["id"], C["dim"] if not on else C["sel"])
                put(body, i, 13, clip(m["title"], mw - 30), C["fg"] if not on else C["sel"])
                put(body, i, mw - 14, m["state"], C["faint"] if not on else C["sel"])
        if side:
            bar, done, total = progress(ini, 12)
            running = sum(1 for m in ms if live_of(m["id"]))
            needs = sum(1 for m in ms if m.get("needs") or m.get("held"))
            rows = [(g, gs, ini["state"].capitalize(), "fg"),
                    (G["initiative"], "accent", (initiative(ini.get("initiative")) or {}).get("title", "no initiative"), "fg"),
                    (G["check"], "green", f"{done}/{total} merged", "fg"),
                    (G["running"], "yellow", f"{running} running", "fg")]
            if needs:
                rows.append((G["needs"], "accent", f"{needs} need you", "accent"))
            plan = plan_of(ini["id"])
            if plan:
                rows.append((G["decision"], DECISION_STYLE[plan["state"]],
                             f"planned by {plan['id']}" if plan["state"] == "accepted" else f"plan proposed in {plan['id']}",
                             "fg"))
            properties(win, 3, w - side - 1, side, rows)
        gate = {"draft": [("p", "propose its plan: a decision")], "planned": [("s", "start it")],
                "active": [("v", "open its review")], "review": [("v", "done")]}.get(ini["state"], [])
        if ini["state"] not in ("done", "abandoned"):
            gate.append(("x", "abandon"))
        keys_line(win, h - 1, 2, gate + [("tab", "next tab"), ("↑↓", "select"), ("⏎", "open mission"), ("esc", "close")])

    def ticket_drive(self, win, t):
        d = t["obj"]
        h, w, side, mw = self.two_columns(win)
        st = "fg" if d["state"] == "active" else "faint"
        self.crumb(win, ["Drives", f"{d['id']}  {d['name']}"], G["drive"], st)
        put(win, 3, 2, G["drive"], C[st])
        put(win, 3, 4, f"{d['id']}  {d['name']}", C["fg"] | curses.A_BOLD)
        names = ["Files", "History"]
        tabs(win, 5, 2, names, t.get("tab", 0))
        files = t.get("tab", 0) == 0
        if files:  # the files take the whole width; the properties stay on History
            side = 0
        body = win.derwin(h - 9, w - 4 if files else mw, 7, 2)
        if files:
            self.browse(body, d, t)
        else:
            for i, (head, sid, how) in enumerate(d["saves"]):
                put(body, i * 2, 0, G["check"], C["green"])
                put(body, i * 2, 2, head, C["dim"])
                put(body, i * 2, 12, f"saved by {sid} {G['dot']} {how}", C["fg"])
        if side:
            rows = [(G["drive"], st, d["state"].capitalize(), "fg"),
                    (G["dot"], "violet" if d["scope"] == "project" else "dim", f"{d['scope']} scope", "fg"),
                    (G["dot"], "dim", f"{d['lifetime']} lifetime", "fg"),
                    (G["dot"], "dim", f"{d['layout']} layout", "fg"),
                    (G["session"], "dim", f"writers: {d['writers']}", "fg"),
                    (G["check"], "green", f"head {d['head']}", "fg")]
            if d["mission"]:
                m = mission(d["mission"])
                rows.insert(1, (mmark(m)[0], mmark(m)[1], f"{m['id']}  {m['title']}", "fg"))
            properties(win, 3, w - side - 1, side, rows)
        keys_line(win, h - 1, 2, [("tab", "next tab"), ("↑↓", "move"), ("⏎", "open / fold"), ("←", "fold"), ("esc", "back")])

    def ticket_decision(self, win, t):
        """A decision in plain words: what, what we gain, what we risk, how big; then its delta,
        the drafts it writes in the Product and the Architecture when it is accepted."""
        d = t["obj"]
        h, w, side, mw = self.two_columns(win)
        st = DECISION_STYLE[d["state"]]
        self.crumb(win, ["Decisions", f"{d['id']}  {d['title']}"], G["decision"], st)
        put(win, 3, 2, G["decision"], C[st])
        put(win, 3, 4, clip(d["title"], mw - 2), C["fg"] | curses.A_BOLD)
        tab = t.get("tab", 0)
        tabs(win, 5, 2, ["Decision", f"Delta {len(d['delta'])}"], tab)
        body = win.derwin(h - 9, mw, 7, 2)
        if tab == 0:
            y = self.paragraph(body, 0, 0, mw, None, [d["body"]])
            y = self.paragraph(body, y, 0, mw, "We gain", [d["gain"]], "green", bullet=G["check"])
            y = self.paragraph(body, y, 0, mw, "We risk", [d["risk"]], "orange", bullet=G["warn"])
            size, what = d["size"]
            y = self.paragraph(body, y, 0, mw, "Size", [f"{size}: {what}"], DECISION_SIZES[size])
            if d["authorizes"]:
                y = self.paragraph(body, y, 0, mw, "Authorizes", d["authorizes"], "accent", bullet=G["arrow"])
            if d.get("why_not"):
                y = self.paragraph(body, y, 0, mw, None, [d["why_not"]], "red")
            if d.get("review_if"):
                self.paragraph(body, y, 0, mw, "Review it if", [d["review_if"]], "dim")
        else:
            applied = d["state"] == "accepted"
            note = ("Applied when it was accepted." if applied else
                    "Drafts: accepting the decision writes them." if d["state"] == "proposed" else
                    "Never applied." if d["state"] == "rejected" else "Applied, then replaced by " + d.get("superseded_by", ""))
            put(body, 0, 0, clip(note, mw), C["dim"])
            y = 2
            if not d["delta"]:
                put(body, y, 0, "No entry: this decision only traces a choice.", C["faint"])
            for page in ("Product", "Architecture"):
                lines = [x for x in d["delta"] if x[1] == page]
                if not lines or y >= h - 11:
                    continue
                put(body, y, 0, page.upper(), C["faint"])
                y += 1
                for op, _, sec, eid, text, status in lines:
                    style = {"+": "green", "~": "yellow", "-": "red"}[op]
                    put(body, y, 2, op, C[style] | curses.A_BOLD)
                    put(body, y, 4, clip(f"{sec:<12} {eid:<14} {text}", mw - 18), C["fg"] if applied else C["dim"])
                    if status:
                        put(body, y, mw - 10, status, C["faint"])
                    y += 1
                y += 1
            put(body, max(y, h - 12), 0, clip("A merged mission turns a proposed entry live; it never adds one.",
                                              mw), C["faint"])
        if side:
            rows = [(G["decision"], st, d["state"].capitalize(), "fg"),
                    (G["dot"], DECISION_KINDS[d["kind"]], f"{d['kind']} decision", "fg"),
                    (G["dot"], DECISION_SIZES[d["size"][0]], f"size {d['size'][0]}", "fg"),
                    (G["arrow"], "dim", f"from {d['from']}", "fg")]
            if d.get("supersedes"):
                rows.append((G["arrow"], "faint", f"supersedes {d['supersedes']}", "fg"))
            if d.get("superseded_by"):
                rows.append((G["arrow"], "faint", f"superseded by {d['superseded_by']}", "fg"))
            properties(win, 3, w - side - 1, side, rows)
        keys = [("tab", "next tab")] + ([("v", "accept and apply"), ("x", "reject")] if d["state"] == "proposed" else [])
        keys_line(win, h - 1, 2, keys + [("esc", "close")])

    def ticket_research(self, win, t):
        x = t["obj"]
        h, w, side, mw = self.two_columns(win)
        st = RESEARCH_STYLE[x["state"]]
        self.crumb(win, ["Research", f"{x['id']}  {x['title']}"], G["note"], st)
        put(win, 3, 2, G["note"], C[st])
        put(win, 3, 4, clip(x["title"], mw - 2), C["fg"] | curses.A_BOLD)
        y = self.paragraph(win, 5, 2, mw, "Finding", [x["finding"]])
        y = self.paragraph(win, y, 2, mw, "Sources", x["sources"], "dim", bullet=G["dot"])
        self.paragraph(win, y, 2, mw, "Feeds", x["feeds"], "accent", bullet=G["arrow"])
        if side:
            properties(win, 3, w - side - 1, side, [
                (G["note"], st, x["state"].capitalize(), "fg"),
                (G["dot"], RESEARCH_KINDS[x["kind"]], x["kind"], "fg"),
                (G["clock"], "dim", f"checked {x['checked']} ago", "fg"),
                (G["user"], "dim", f"by {x['by']}", "fg")])
        keys = ([("r", "check it again")] if x["state"] == "stale" else []) + [("esc", "close")]
        keys_line(win, h - 1, 2, keys)


    # ------------------------------------------------------------ product tickets (proposal)
    def paragraph(self, win, y, x, w, title, lines, style="fg", bullet=None):
        h = win.getmaxyx()[0]
        if title:
            put(win, y, x, title, C["fg"] | curses.A_BOLD)
            y += 1
        for line in lines:
            text = f"{bullet} {line}" if bullet else line
            for part in textwrap.wrap(text, w - 2) or [""]:
                if y >= h - 2:
                    return y
                put(win, y, x, part, C[style])
                y += 1
        return y + 1

    def ticket_feature(self, win, t):
        f = t["obj"]
        h, w, side, mw = self.two_columns(win)
        st = FEATURE_STYLE[f["status"]]
        self.crumb(win, ["Product", "Features", f"{f['id']}  {f['title']}"], G[f["status"]], st)
        put(win, 3, 2, G[f["status"]], C[st])
        put(win, 3, 4, clip(f["title"], mw - 2), C["fg"] | curses.A_BOLD)
        tabs(win, 5, 2, ["Overview", "History"], t.get("tab", 0))
        body = win.derwin(h - 9, mw, 7, 2)
        if t.get("tab", 0) == 0:
            y = self.paragraph(body, 0, 0, mw, None, [f["outcome"]])
            y = self.paragraph(body, y, 0, mw, "Behaviour", f["behaviour"], bullet=G["dot"])
            if f["out"]:
                y = self.paragraph(body, y, 0, mw, "Out of scope", f["out"], "dim", bullet=G["fail"])
            notes = [n for n in TICKETS + PITFALLS if f["id"] in n["links"]
                     and n.get("status", "active") not in ("done", "won't do")]
            if notes:
                self.paragraph(body, y, 0, mw, "Open tickets and pitfalls",
                               [f"{n['id']}  {n['title']}" for n in notes], "dim", bullet=G["note"])
        else:
            events = []
            if f.get("pitch"):
                events.append((G["shaped"], "accent", f"shaped in {f['pitch']}: proposed"))
                events.append((G["bet"], "green", f"human bet on {f['pitch']}"))
            for mid in f["missions"]:
                m = mission(mid)
                kind = next((k for k, fid in MISSION_DELTA.get(mid, []) if fid == f["id"]), "~")
                g, gs = mmark(m)
                events.append((g, gs, f"{mid} {m['title']}: {kind}{f['id']} {G['dot']} {m['state']}"))
            events.append((G["release"], "dim", f"first released in {f['release']}"))
            for i, (g, gs, text) in enumerate(events[: h - 11]):
                put(body, i, 1, g, C[gs])
                put(body, i, 4, clip(text, mw - 6), C["dim"])
        if side:
            rows = [(G[f["status"]], st, f["status"].capitalize(), "fg"), (G["release"], "dim", f["release"], "fg")]
            rows += [(G["dot"], "accent", next(c["term"] for c in TERMS if c["id"] == cid), "fg") for cid in f["terms"]]
            y = 3 + properties(win, 3, w - side - 1, side, rows) + 1
            y += properties(win, y, w - side - 1, side,
                            [(G["file"], "faint", p, "dim") for p in f["paths"]] or [(G["dot"], "faint", "none", "dim")], "Paths") + 1
            proofs = [(G["check"], "green", p, "dim") for p in f["proofs"]] or [(G["warn"], "orange", "no outcome check", "orange")]
            y += properties(win, y, w - side - 1, side, proofs, "Outcome checks") + 1
            if f["decisions"]:
                properties(win, y, w - side - 1, side,
                           [(G["decision"], "accent", d, "dim") for d in f["decisions"]], "Decided")
        keys_line(win, h - 1, 2, [("tab", "next tab"), ("esc", "close")])

    def ticket_term(self, win, t):
        c = t["obj"]
        h, w, side, mw = self.two_columns(win)
        self.crumb(win, ["Product", "Glossary", f"{c['id']}  {c['term']}"], G["dot"], "accent")
        put(win, 3, 2, c["term"], C["fg"] | curses.A_BOLD)
        y = self.paragraph(win, 5, 2, mw, None, [c["def"]])
        y = self.paragraph(win, y, 2, mw, "What it is not", [c["not"]], "dim")
        used = [f for f in FEATURES if c["id"] in f["terms"]]
        self.paragraph(win, y, 2, mw, "Used by", [f"{f['id']}  {f['title']}" for f in used] or ["no feature"], "dim",
                       bullet=G["arrow"])
        keys_line(win, h - 1, 2, [("esc", "close")])

    def ticket_component(self, win, t):
        c = t["obj"]
        h, w, side, mw = self.two_columns(win)
        self.crumb(win, ["Knowledge", "Architecture", f"{c['id']}  {c['name']}"], G["arch"], "dim")
        put(win, 3, 2, c["name"], C["fg"] | curses.A_BOLD)
        y = self.paragraph(win, 5, 2, mw, None, [c["does"]])
        y = self.paragraph(win, y, 2, mw, "Where", [c["path"]], "dim", bullet=G["file"])
        y = self.paragraph(win, y, 2, mw, "Uses", c["uses"] or ["nothing"], "dim", bullet=G["arrow"])
        feats = [f for f in FEATURES if any(p in c["path"] for p in f["paths"])]
        self.paragraph(win, y, 2, mw, "Features built here", [f"{f['id']}  {f['title']}" for f in feats], "dim",
                       bullet=G["dot"])
        keys_line(win, h - 1, 2, [("esc", "close")])

    def ticket_pitch(self, win, t):
        pt = t["obj"]
        h, w, side, mw = self.two_columns(win)
        st = PITCH_STYLE[pt["state"]]
        self.crumb(win, ["Shaping", f"{pt['id']}  {pt['title']}"], G[pt["state"]], st)
        put(win, 3, 2, G[pt["state"]], C[st])
        put(win, 3, 4, clip(pt["title"], mw - 2), C["fg"] | curses.A_BOLD)
        names = ["Pitch", "Research", "Sketches"]
        tab = t.get("tab", 0)
        tabs(win, 5, 2, names, tab)
        body = win.derwin(h - 9, mw, 7, 2)
        if tab == 0:
            y = self.paragraph(body, 0, 0, mw, "Problem", [pt["problem"]])
            y = self.paragraph(body, y, 0, mw, "Appetite", [pt["appetite"]], "dim")
            if pt["solution"]:
                y = self.paragraph(body, y, 0, mw, "Solution", [pt["solution"]])
            if pt["holes"]:
                y = self.paragraph(body, y, 0, mw, "Rabbit holes", pt["holes"], "dim", bullet=G["warn"])
            if pt["nogos"]:
                y = self.paragraph(body, y, 0, mw, "No-gos", pt["nogos"], "dim", bullet=G["fail"])
            if pt["delta"]:
                self.paragraph(body, y, 0, mw, "Product delta",
                               [f"{k} {fid}  {title}" for k, fid, title in pt["delta"]], "accent")
        elif tab == 1:
            notes = [n for n in RESEARCH if n["id"] in pt["research"] or pt["id"] in n["feeds"]]
            if not notes:
                put(body, 0, 0, "No research yet: the product agent or a bench writes it.", C["dim"])
            for i, n in enumerate(notes):
                put(body, i * 2, 0, G["note"], C[RESEARCH_STYLE[n["state"]]])
                put(body, i * 2, 2, n["id"], C["dim"])
                put(body, i * 2, 12, clip(n["title"], mw - 14), C["fg"])
                put(body, i * 2 + 1, 12, clip(n["finding"], mw - 14), C["faint"])
        else:
            wss = [sketch(wid) for wid in pt["sketches"]]
            if not wss:
                put(body, 0, 0, "No sketch yet: the product agent opens one to try the idea.", C["dim"])
            y = 0
            for ws in wss:
                put(body, y, 0, G["sketch"], C[SKETCH_STYLE[ws["status"]]])
                put(body, y, 2, ws["id"], C["dim"])
                put(body, y, 12, clip(ws["title"], mw - 30), C["fg"] | curses.A_BOLD)
                put(body, y, mw - 16, f"{ws['kind']}, {ws['status']}", C["faint"])
                y += 1
                y = self.variants(body, y, 2, mw - 2, ws) + 1
            put(body, h - 11, 0, "The chosen variant becomes the outcome check the mission must meet.", C["faint"])
        if side:
            rows = [(G[pt["state"]], st, pt["state"].capitalize(), "fg"), (G["clock"], "dim", pt["appetite"], "fg")]
            if pt["delivery"]:
                ini = next(i for i in DELIVERIES if i["id"] == pt["delivery"])
                rows.append((G["delivery"], DELIVERY_STYLE[ini["state"]][1], ini["title"], "fg"))
            if pt.get("initiative"):
                rows.append((G["initiative"], "accent", initiative(pt["initiative"])["title"], "fg"))
            bet_by = next((d for d in DECISIONS if f"bet on {pt['id']}" in d["authorizes"]), None)
            if bet_by:
                rows.append((G["decision"], DECISION_STYLE[bet_by["state"]],
                             f"bet {'by' if bet_by['state'] == 'accepted' else 'proposed in'} {bet_by['id']}", "fg"))
            rows += [(G["ticket"], "violet", f"answers {r}", "fg") for r in pt.get("requests", [])]
            rows += [(G["bench"], "dim", f"bench {b}", "fg") for b in pt.get("benches", [])]
            properties(win, 3, w - side - 1, side, rows)
        keys = [("tab", "next tab")]
        if pt["state"] == "shaped":
            keys += [("b", "bet"), ("x", "drop")]
        elif pt["state"] in ("idea", "exploring"):
            keys += [("x", "drop")]
        keys_line(win, h - 1, 2, keys + [("esc", "close")])

    def variants(self, win, y, x, w, ws):
        """The sketch's variants side by side; the chosen one in green. Returns the next row."""
        if not ws["variants"]:
            return y
        vw = max(24, w // len(ws["variants"]))
        bh = max(len(lines) for _, _, lines in ws["variants"]) + 3
        for i, (vid, label, lines) in enumerate(ws["variants"]):
            chosen = ws["chosen"] == vid
            card = box(win, y, x + i * vw, bh, vw - 1, C["green"] if chosen else C["faint"],
                       f"{vid} {label}" + (" ✓ chosen" if chosen else ""))
            for j, line in enumerate(lines):
                put(card, 1 + j, 2, clip(line, vw - 6), C["fg"] if line.startswith("$") or chosen else C["dim"])
        return y + bh

    def ticket_sketch(self, win, t):
        ws = t["obj"]
        h, w, side, mw = self.two_columns(win)
        st = SKETCH_STYLE[ws["status"]]
        self.crumb(win, ["Sketches", f"{ws['id']}  {ws['title']}"], G["sketch"], st)
        put(win, 3, 2, G["sketch"], C[st])
        put(win, 3, 4, clip(ws["title"], mw - 2), C["fg"] | curses.A_BOLD)
        names = ["Overview", "Files"]
        tab = t.get("tab", 0)
        tabs(win, 5, 2, names, tab)
        body = win.derwin(h - 9, mw, 7, 2)
        if tab == 0:
            y = self.paragraph(body, 0, 0, mw, None, [ws["purpose"]])
            self.variants(body, y, 0, mw - 1, ws)
        else:
            d = {"id": ws["id"], "state": "active", "files": ws["files"], "head": "drive", "saves": [("-", "product", "")]}
            self.browse(body, d, t)
        if side:
            rows = [(G["sketch"], st, ws["status"].capitalize(), "fg"), (G["dot"], "dim", ws["kind"], "fg"),
                    (G["session"], "dim", f"writers: {ws['writers']}", "fg"),
                    (G["session"], "dim", f"readers: {ws['readers']}", "fg")]
            y = 3 + properties(win, 3, w - side - 1, side, rows) + 1
            properties(win, y, w - side - 1, side, [(G["arrow"], "accent", link, "dim") for link in ws["links"]], "Linked to")
        keys = [("tab", "next tab")]
        if ws["status"] == "in review":
            keys += [("v", "choose a variant")]
        keys_line(win, h - 1, 2, keys + [("l", "link to a mission"), ("esc", "close")])

    def ticket_optimization(self, win, t):
        o = t["obj"]
        h, w, side, mw = self.two_columns(win)
        st = OPT_STYLE[o["state"]]
        self.crumb(win, ["Health", "Improvements", f"{o['id']}  {o['title']}"], G["signal"], st)
        put(win, 3, 2, G["signal"], C[st])
        put(win, 3, 4, clip(o["title"], mw - 2), C["fg"] | curses.A_BOLD)
        y = 5
        for label, value, style in [("Measured now", o["baseline"], "fg"), ("Expected gain", o["gain"], "green"),
                                    ("Cost", o["cost"], "orange"), ("Pays back after", o["payback"], "fg"),
                                    ("Confidence", o["confidence"], "dim"), ("Trial", o["trial"], "dim")]:
            put(win, y, 2, label, C["faint"])
            for part in textwrap.wrap(value, mw - 22) or [""]:
                put(win, y, 20, part, C[style])
                y += 1
        if o["measured"]:
            y += 1
            put(win, y, 2, "Measured in the trial", C["fg"] | curses.A_BOLD)
            put(win, y + 1, 2, clip(o["measured"], mw - 4), C["green"])
            y += 3
        if o.get("why"):
            put(win, y, 2, clip(o["why"], mw - 4), C["dim"])
        if side:
            rows = [(G["signal"], st, o["state"].capitalize(), "fg")]
            rows += [(G["signal"], "dim", f"from {c}", "fg") for c in o["from"]]
            properties(win, 3, w - side - 1, side, rows)
        keys = [("v", "start the trial"), ("x", "dismiss")] if o["state"] == "proposed" else \
            ([("v", "keep"), ("x", "revert")] if o["state"] == "trial" else [])
        keys_line(win, h - 1, 2, keys + [("esc", "close")])

    def ticket_bench(self, win, t):
        b = t["obj"]
        h, w, side, mw = self.two_columns(win)
        st = BENCH_STYLE[b["state"]]
        self.crumb(win, ["Discovery", "Bench", f"{b['id']}  {b['title']}"], G["bench"], st)
        put(win, 3, 2, G["bench"], C[st])
        put(win, 3, 4, clip(b["title"], mw - 2), C["fg"] | curses.A_BOLD)
        tab = t.get("tab", 0)
        tabs(win, 5, 2, ["Pipeline", "Problem", "Options"], tab)
        if tab == 0:
            self.bench_pipeline(win.derwin(h - 9, mw, 7, 2), b, t)
            tab = -1
        else:
            tab -= 1
        if tab == 0:
            y = self.paragraph(win, 7, 2, mw, None, [b["problem"]])
            y = self.paragraph(win, y, 2, mw, "Constraints", [f"{src:<9} {text}" for src, text in b["constraints"]],
                               "dim", bullet=G["dot"])
            y = self.paragraph(win, y, 2, mw, "Criteria", [f"{name}, {weight}" for name, weight in b["criteria"]],
                               "dim", bullet=G["dot"])
            r = b["recommend"]
            if r and y < h - 4:
                put(win, y, 2, "Recommended" if b["state"] == "recommended" else "Chosen", C["fg"] | curses.A_BOLD)
                put(win, y + 1, 4, clip(r["choice"], mw - 6), C["green"] | curses.A_BOLD)
                y = self.paragraph(win, y + 2, 4, mw - 2, None, [r["why"], r["confidence"]], "dim")
                y = self.paragraph(win, y, 2, mw, "Choosing it writes", r["then"], "accent", bullet=G["arrow"])
            elif y < h - 3:
                left = {"asked": "research next: candidates are not listed yet",
                        "researching": "research drops the candidates that break a constraint, then spikes the rest",
                        "trying": "one spike session a candidate, the same task, measured by the same script"}
                put(win, y, 2, clip(left.get(b["state"], ""), mw - 4), C["dim"])
        elif tab == 1:
            y = 7
            keys = ["lines", "binary", "build", "tests"]
            put(win, y, 4, clip(f"{'candidate':<32}{'':10}" + "".join(f"{k:>10}" for k in keys) + f"{'score':>7}", mw - 4),
                C["faint"])
            y += 1
            for c in b["candidates"]:
                if y >= h - 2:
                    break
                vs = BENCH_VERDICT[c["verdict"]]
                line = f"{clip(c['name'], 30):<32}{c['verdict']:<10}" + "".join(f"{c['measures'].get(k, ''):>10}" for k in keys)
                line += f"{c['score'] if c['score'] is not None else '':>7}"
                put(win, y, 2, G["check"] if c["verdict"] == "chosen" else G["dot"], C[vs])
                put(win, y, 4, clip(line, mw - 4), C["faint"] if c["verdict"] == "dropped" else C["fg"])
                put(win, y, 36, c["verdict"], C[vs])
                if c["note"]:
                    put(win, y + 1, 6, clip(c["note"], mw - 8), C["dim"])
                    y += 1
                y += 2
        if side:
            rows = [(G.get(b["state"], G["dot"]), st, b["state"].capitalize(), "fg"),
                    (G["user"], "dim", f"asked by {b['asked_by']}", "fg")]
            rows += [(G["arrow"], "accent", f"for {x}", "fg") for x in b["for"]]
            rows += [(G["note"], "green", x, "fg") for x in b["research"]]
            rows += [(G["session"], "dim", f"try {c['session']}", "fg") for c in b["candidates"] if c["session"]]
            rows.insert(1, (G["dot"], "dim", f"{b['kind']} decision", "fg"))
            properties(win, 3, w - side - 1, side, rows)
        keys = [("⏎", "send"), ("esc", "cancel")] if self.input is not None else \
            ([("a", "answer the workshop")] if b["waiting"] else []) + \
            ([("v", "choose"), ("x", "drop")] if b["state"] == "recommended" else []) + [("tab", "next tab"), ("esc", "close")]
        keys_line(win, h - 1, 2, keys)

    def bench_pipeline(self, win, b, t):
        """The stages as a stepper, the loop between trying and the workshop, then the rounds."""
        h, w = win.getmaxyx()
        cur = BENCH_STAGE[b["state"]]
        x = 0
        for i, name in enumerate(BENCH_STAGES):
            done = i < cur or b["state"] == "decided"
            mark = G["check"] if done else (G["needs"] if i == cur else G["dot"])
            st = C["green"] if done else (C["accent"] | curses.A_BOLD) if i == cur else C["faint"]
            if i == 4:
                loop_x = x
            if i == 3:
                try_x = x
            put(win, 0, x, f"{mark} {name}", st)
            x += len(name) + 2
            if i < len(BENCH_STAGES) - 1:
                put(win, 0, x, G["h"], C["faint"])
                x += 2
        # the workshop sends the bench back to trying as long as the human asks for more
        arc = "╰" + "─" * max(0, loop_x - try_x - 2) + "╯" if not ASCII else "+" + "-" * max(0, loop_x - try_x - 2) + "+"
        put(win, 1, try_x, arc, C["accent"] if cur in (3, 4) else C["faint"])
        put(win, 1, try_x + len(arc) + 1, "↺ until you are satisfied" if not ASCII else "loops until you are satisfied",
            C["accent"] if cur in (3, 4) else C["faint"])
        y = 3
        put(win, y, 0, "Workshop", C["fg"] | curses.A_BOLD)
        if not b["workshop"]:
            put(win, y + 1, 0, "Not yet: the bench opens one when it has options to show.", C["dim"])
            return
        y += 1
        for n, (who, where, said, changed) in enumerate(b["workshop"]):
            if y >= h - 5:
                break
            mine = who == "you"
            put(win, y, 0, f"R{n + 1}", C["faint"])
            put(win, y, 4, G["user"] if mine else G["bench"], C["accent"] if mine else C["violet"])
            put(win, y, 6, f"{'you' if mine else 'the bench'} {G['dot']} {where}", C["dim"])
            y += 1
            for part in textwrap.wrap(said, w - 8)[: 3]:
                put(win, y, 6, part, C["fg"])
                y += 1
            if changed:
                put(win, y, 6, clip(f"{G['arrow']} changed: {changed}", w - 7), C["green"])
                y += 1
        if b["waiting"]:
            active = self.input is not None
            bx = box(win, max(y, h - 5), 0, 3, w, C["accent"] if active else C["faint"])
            text = (self.input + ("▏" if not ASCII else "_")) if active else \
                f"Your answer for round {len(b['workshop']) + 1}…   (a)"
            put(bx, 1, 2, clip(text, w - 6), C["fg"] if active else C["faint"])
            put(win, h - 1, 0, clip(f"or from your own Claude: minifactory bench workshop {b['id']} pulls the drive "
                                    f"and pushes your answer", w - 1), C["faint"])

    def ticket_release(self, win, t):
        r = t["obj"]
        h, w, side, mw = self.two_columns(win)
        st = RELEASE_STYLE[r["state"]]
        self.crumb(win, ["Releases", r["id"]], G[r["state"]], st)
        put(win, 3, 2, G[r["state"]], C[st])
        put(win, 3, 4, f"Release {r['id']}", C["fg"] | curses.A_BOLD)
        names = ["Scope", "Notes", "Outcomes"]
        tab = t.get("tab", 0)
        tabs(win, 5, 2, names, tab)
        body = win.derwin(h - 9, mw, 7, 2)
        bump, why = release_bump(r)
        delta = release_delta(r)
        if tab == 0:
            bar, done, total = self.release_progress(r, 30)
            put(body, 0, 0, bar, C["green"] if done == total else C["accent"])
            put(body, 0, 32, f"{done} of {total} missions merged", C["dim"])
            y = 2
            for mid in r["missions"]:
                m = mission(mid)
                g, gs = mmark(m)
                put(body, y, 1, g, C[gs])
                put(body, y, 3, mid, C["dim"])
                put(body, y, 13, clip(m["title"], mw - 30), C["fg"])
                put(body, y, mw - 14, m["state"], C["faint"])
                y += 1
            for mid, to, why_ in r["slipped"]:
                y += 1
                put(body, y, 1, G["arrow"], C["orange"])
                put(body, y, 3, clip(f"{mid} slipped to {to}: {why_}", mw - 4), C["orange"])
        elif tab == 1:
            groups = [("Added", [d for d in delta if d[0] == "+"]), ("Changed", [d for d in delta if d[0] == "~"])]
            y = 0
            put(body, y, 0, f"# {r['id']}  (generated from the product deltas; the release agent writes the prose)", C["faint"])
            y += 2
            for title, items in groups:
                if not items:
                    continue
                put(body, y, 0, f"## {title}", C["fg"] | curses.A_BOLD)
                y += 1
                for _, fid, ftitle in items:
                    f = feature(fid)
                    put(body, y, 0, f"- {ftitle}: {f['outcome'] if f else ''}"[: mw - 1], C["fg"])
                    y += 1
                y += 1
            fixed = [ticket(x) for mid in r["missions"] for x in mission(mid).get("closes", [])
                     if ticket(x) and ticket(x)["type"] in ("DEF", "ALR")]
            put(body, y, 0, "## Fixed", C["fg"] | curses.A_BOLD)
            put(body, y + 1, 0, "- " + (", ".join(n["title"] for n in fixed) or "nothing"), C["dim"])
        else:
            if not r["proofs"]:
                put(body, 0, 0, "Outcome checks run on the candidate's exact commit, once it is frozen and merged.", C["dim"])
            else:
                put(body, 0, 0, f"Every outcome check at {r['commit']}: one at another commit does not count.", C["faint"])
            for i, (name, res) in enumerate(r["proofs"]):
                g, gs = {"passed": (G["check"], "green"), "failed": (G["fail"], "red"),
                         "running": (smark({"state": "running"})[0], "yellow")}[res]
                put(body, 2 + i, 1, g, C[gs])
                put(body, 2 + i, 4, name, C["fg"])
                put(body, 2 + i, 30, res, C[gs])
        if side:
            rows = [(G[r["state"]], st, r["state"].capitalize(), "fg"),
                    (G["arrow"], "violet", f"{bump}: {why}", "fg")]
            if r["commit"]:
                rows.append((G["commit"], "dim", f"commit {r['commit']}", "fg"))
            rows.append((G["branch"] or G["dot"], "dim", f"tag {r['id']}" + (" (made)" if r["state"] == "released" else ""), "fg"))
            for x in r["deliveries"]:
                ini = next(i for i in DELIVERIES if i["id"] == x)
                rows.append((G["delivery"], DELIVERY_STYLE[ini["state"]][1], ini["title"], "fg"))
            y = 3 + properties(win, 3, w - side - 1, side, rows) + 1
            if delta:
                properties(win, y, w - side - 1, side, [(G["map"], "accent", f"{k}{fid} {title}", "dim")
                                                       for k, fid, title in delta], "Product delta")
        keys = [("tab", "next tab")]
        if r["state"] == "candidate":
            keys += [("v", "cut the release")]
        elif r["state"] == "planned":
            keys += [("f", "freeze")]
        keys_line(win, h - 1, 2, keys + [("esc", "close")])

    # ------------------------------------------------------------ check runs
    @staticmethod
    def check_tabs(r):
        return ["Graph", "Logs"] + (["Sent back"] if r.get("sent") else []) + ["ci.yml"]

    def ticket_checkrun(self, win, t):
        r = t["obj"]
        h, w, side, mw = self.two_columns(win)
        g, gs = cmark(r["state"])
        m = mission(r["mission"])
        self.crumb(win, ["Checks", f"{r['id']}  ci {G['dot']} PR #{r['pr']} {m['title']}"], g, gs)
        put(win, 3, 2, g, C[gs])
        put(win, 3, 4, clip(f"ci on PR #{r['pr']}, {m['id']} {m['title']}", mw - 2), C["fg"] | curses.A_BOLD)
        names = self.check_tabs(r)
        tab = t.get("tab", 0) % len(names)
        tabs(win, 5, 2, names, tab)
        body = win.derwin(h - 9, mw, 7, 2)
        t["sel"] = t.get("sel", 0) % len(r["jobs"])
        name = names[tab]
        if name != "Graph":
            # a frame around a file-like tab, as around a drive's files: what it is in the top
            # border, how long it is in the bottom one
            bh, bw = body.getmaxyx()
            frame(body, C["faint"])
            if name == "Logs":
                j = (t.get("jobs") or r["jobs"])[t["sel"] % len(t.get("jobs") or r["jobs"])]
                top, bottom = " Jobs ", f" {len(j['log'])} lines {G['dot']} {j['state']} "
                put(body, 0, 22, "┬" if not ASCII else "+", C["faint"])
                put(body, bh - 1, 22, "┴" if not ASCII else "+", C["faint"])
                put(body, 0, 25, clip(f" {j['label']} ", bw - 30), C["dim"])
            elif name == "Sent back":
                top, bottom = f" {r['sent']['fix']} ", f" to the {r['sent']['to']} "
            else:
                top, bottom = " .github/workflows/ci.yml ", f" {len(CI_YML)} lines {G['dot']} at {r['head']} "
            put(body, 0, 2, top, C["dim"])
            put(body, bh - 1, max(2, bw - len(bottom) - 2), bottom, C["faint"])
            body = body.derwin(bh - 2, bw - 3, 1, 2)
        {"Graph": self.check_graph, "Logs": self.check_logs, "Sent back": self.check_sent,
         "ci.yml": self.check_yml}[name](body, r, t)
        if side:
            rows = [(g, gs, r["state"].capitalize(), "fg"), (mmark(m)[0], mmark(m)[1], m["id"], "fg"),
                    (G["merge"], "dim", f"PR #{r['pr']}, refs/pull/{r['pr']}/merge", "fg"),
                    (G["commit"], "dim", f"head {r['head']}", "fg"),
                    (G["branch"] or G["dot"], "dim", f"on {r['base']}", "fg"),
                    (G["session"], "dim", f"pushed by {r['push']}", "fg"), (G["clock"], "dim", rdur(r) or "-", "fg")]
            y = 3 + properties(win, 3, w - side - 1, side, rows) + 1
            properties(win, y, w - side - 1, side, [(G["arrow"], gs, r["then"], "dim")], "Then")
        keys = [("tab", "next tab"), ("↑↓", "job"), ("⏎", "logs")] + \
            ([("r", "rerun failed")] if r["state"] == "failed" else []) + [("esc", "back")]
        keys_line(win, h - 1, 2, keys)

    def check_graph(self, win, r, t):
        """The jobs as GitHub Actions draws a workflow: a column per stage, a line from what a
        job needs to the job; a skipped job keeps its place, greyed, with its condition below."""
        h, w = win.getmaxyx()
        put(win, 0, 0, clip(f"GitHub Actions {G['dot']} ubuntu-latest {G['dot']} {r['then']}", w - 1), C["faint"])
        jobs = r["jobs"]
        level = {}
        for j in jobs:  # checks.toml lists a job after what it needs
            level[j["label"]] = 1 + max((level[k["label"]] for k in jobs if k["name"] in j["needs"]), default=-1)
        cols = [[j for j in jobs if level[j["label"]] == c] for c in range(max(level.values()) + 1)]
        flat = [j for col in cols for j in col]
        t["jobs"] = flat
        sel = flat[t["sel"] % len(flat)]
        room = h - 5
        bh = 3 if max(len(c) for c in cols) * 3 <= room else 1
        gap = 6
        bw = max(12, min(26, (w - 1 - gap * (len(cols) - 1)) // len(cols)))
        at = {}
        for c, col in enumerate(cols):
            for i, j in enumerate(col):
                at[j["label"]] = (2 + i * bh, c * (bw + gap))
        cells = {}  # (y, x) -> (directions, style): crossing lines merge into one junction

        def mark(y, x, d, st):
            ds, old = cells.get((y, x), ("", st))
            cells[(y, x)] = (ds + d, st if old == C["faint"] else old)

        for j in flat:  # lines first, the boxes go over their ends
            qy, qx = at[j["label"]]
            for p in (k for k in jobs if k["name"] in j["needs"]):
                py, px = at[p["label"]]
                py, qm = py + bh // 2, qy + bh // 2
                st = C[{"passed": "green", "failed": "red"}.get(p["state"], "faint")]
                jx = px + bw + gap // 2
                for x in range(px + bw, jx):
                    mark(py, x, "LR", st)
                mark(py, jx, "L", st)
                for x in range(jx + 1, qx):
                    mark(qm, x, "LR", st)
                mark(qm, jx, "R", st)
                lo, hi = min(py, qm), max(py, qm)
                for y in range(lo, hi + 1):
                    mark(y, jx, ("D" if y < hi else "") + ("U" if y > lo else ""), st)
        shapes = {"LR": "─", "DU": "│", "DR": "╭", "DL": "╮", "RU": "╰", "LU": "╯", "LRU": "┴", "DLR": "┬",
                  "DRU": "├", "DLU": "┤", "DLRU": "┼", "L": "─", "R": "─", "U": "│", "D": "│"}
        for (y, x), (ds, st) in cells.items():
            key = "".join(sorted(set(ds)))
            ch = shapes.get(key, "┼")
            if ASCII:
                ch = "-" if key in ("LR", "L", "R") else "|" if key in ("DU", "U", "D") else "+"
            put(win, y, x, ch, st)
        for j in flat:
            y, x = at[j["label"]]
            on = j is sel
            g, gs = cmark(j["state"])
            dim = j["state"] in ("skipped", "cancelled", "queued")
            text = clip(j["label"], bw - 7 - len(j["dur"]))
            if bh == 3:
                b = box(win, y, x, 3, bw, C["accent"] if on else C["faint"])
                put(b, 1, 2, g, C[gs])
                put(b, 1, 4, text, (C["faint"] if dim else C["fg"]) | (curses.A_BOLD if on else 0))
                put(b, 1, bw - 2 - len(j["dur"]), j["dur"], C["faint"])
            else:
                put(win, y, x, " " * bw, C["sel"] if on else C["faint"])
                put(win, y, x + 1, g, C["sel"] if on else C[gs])
                put(win, y, x + 3, text, C["sel"] if on else (C["faint"] if dim else C["fg"]))
                put(win, y, x + bw - 1 - len(j["dur"]), j["dur"], C["sel"] if on else C["faint"])
        y = min(h - 2, 3 + max(len(c) for c in cols) * bh)
        g, gs = cmark(sel["state"])
        put(win, y, 0, g, C[gs])
        line = f"{sel['label']} {G['dot']} {sel['state']}" + (f" {G['dot']} needs {', '.join(sel['needs'])}" if sel["needs"] else "")
        put(win, y, 2, clip(line, w - 3), C["fg"])
        why = sel["why"] or (f"if {sel['if']}" if sel["if"] else f"$ {sel['cmd']}")
        if sel["state"] == "failed":
            why = next((ln.strip() for ln in sel["log"] if "FAILED" in ln or "panicked" in ln), why)
        put(win, y + 1, 2, clip(why, w - 3), C["red"] if sel["state"] == "failed" else C["dim"])

    def check_logs(self, win, r, t):
        """A job's output, the way a run page shows it: the list of jobs left, the log right."""
        h, w = win.getmaxyx()
        jobs = t.get("jobs") or r["jobs"]
        t["jobs"] = jobs
        lw = 20
        for i, j in enumerate(jobs[: h]):
            g, gs = cmark(j["state"])
            on = i == t["sel"] % len(jobs)
            if on:
                put(win, i, 0, " " * lw, C["sel"])
            put(win, i, 1, g, C["sel"] if on else C[gs])
            put(win, i, 3, clip(j["label"], lw - 4), C["sel"] if on else C["fg"])
        j = jobs[t["sel"] % len(jobs)]
        x, lw2 = lw + 2, w - lw - 3
        for y in range(h):
            put(win, y, lw, G["v"], C["faint"])
        put(win, 0, x, clip(f"$ {j['cmd']}", lw2), C["fg"] | curses.A_BOLD)
        log = j["log"]
        if j["state"] == "running":
            log = log[: 1 + int(time.time() - NOW) // 2 % len(log)]
        if not log:
            put(win, 2, x, clip(j["why"] or f"{j['state']}: nothing ran", lw2), C["dim"])
            return
        room = h - 2
        for i, line in enumerate(log[-room:]):
            bad = "FAILED" in line or "panicked" in line or line.strip().startswith(("left", "right", "assertion", "error"))
            put(win, 2 + i, x, f"{i + 1 + max(0, len(log) - room):>3}", C["faint"])
            put(win, 2 + i, x + 5, clip(line, lw2 - 6), C["red"] if bad else C["fg"])

    def check_sent(self, win, r, t):
        """What went back to the coder: no agent reads the failure first, the coder gets the
        failing job's log in its fix item and reads it itself."""
        h, w = win.getmaxyx()
        d = r["sent"]
        put(win, 0, 0, clip(f"{d['fix']} {G['dot']} sent back to the {d['to']}", w - 1), C["accent"] | curses.A_BOLD)
        put(win, 1, 0, clip(f"{d['job']}: {d['line']}", w - 1), C["red"])
        put(win, 3, 0, "Attached to the fix item", C["fg"] | curses.A_BOLD)
        job = next(j for j in r["jobs"] if j["label"] == d["job"])
        for i, line in enumerate(job["log"][: h - 5]):
            bad = "FAILED" in line or "panicked" in line or line.strip().startswith(("left", "right", "assertion", "error"))
            put(win, 4 + i, 2, clip(line, w - 3), C["red"] if bad else C["dim"])

    def check_yml(self, win, r, t):
        h, w = win.getmaxyx()
        for i, line in enumerate(CI_YML[: h]):
            key = line.strip()
            st = C["faint"] if key.startswith("#") else C["accent"] if line.startswith("  ") and \
                not line.startswith("   ") else C["violet"] if key.startswith(("needs", "if", "strategy", "matrix")) \
                else C["fg"]
            put(win, i, 0, clip(line, w - 1), st)

    def ticket_cluster(self, win, t):
        c = t["obj"]
        h, w, side, mw = self.two_columns(win)
        st = SIGNAL_STYLE[c["state"]]
        self.crumb(win, ["Health", "Mailbox", f"{c['id']}  {c['title']}"], G["signal"], st)
        put(win, 3, 2, G["signal"], C[st])
        put(win, 3, 4, clip(c["title"], mw - 2), C["fg"] | curses.A_BOLD)
        y = 5
        put(win, y, 2, "Signals", C["fg"] | curses.A_BOLD)
        y += 1
        for src, text, sid, age in c["signals"]:
            mark = {"measured": ("▪", "accent"), "felt": ("▫", "violet"), "reported": ("▸", "orange")}[src]
            put(win, y, 2, mark[0], C[mark[1]])
            put(win, y, 4, f"{src:<9}", C["faint"])
            line = clip(text, mw - 30)
            put(win, y, 14, line, C["fg"])
            put(win, y, 15 + len(line), f"{G['dot']} {sid} {G['dot']} {age}", C["faint"])
            y += 1
        y += 1
        if c["proposal"]:
            put(win, y, 2, "Proposed change" if c["state"] != "resolved" else "Change made", C["fg"] | curses.A_BOLD)
            y = self.paragraph(win, y + 1, 2, mw, None, [c["proposal"]], "accent" if c["state"] == "proposed" else "green")
        elif c["state"] == "needs improvement":
            self.paragraph(win, y, 2, mw, None, ["Three signals from two sessions: the next steward session proposes a change."],
                           "yellow")
        else:
            self.paragraph(win, y, 2, mw, None, ["Forming: under three signals from two sessions, nothing is proposed."], "dim")
        if side:
            sessions = len({x[2] for x in c["signals"]})
            rows = [(G["signal"], st, c["state"].capitalize(), "fg"), (G["dot"], "dim", c["kind"], "fg"),
                    (G["session"], "dim", f"{sessions} sessions", "fg"), (G["clock"], "dim", f"last {c['age']} ago", "fg")]
            properties(win, 3, w - side - 1, side, rows)
        keys = [("v", "accept"), ("x", "dismiss")] if c["state"] == "proposed" else []
        keys_line(win, h - 1, 2, keys + [("esc", "close")])

    # ------------------------------------------------------------ help and acts
    def help_box(self, h, w):
        lines = ["Minifactory factory prototype (fake data; the product side is a proposal)", "",
                 "1-9 0    Home Inbox Initiatives Tickets Product Shaping Missions Health Cost, 0 Settings",
                 "         the other pages: from the sidebar",
                 "<        sidebar / content", "↑↓ j k   move        ←→  columns",
                 "tab ⇧tab next / previous saved view, section of Product, Architecture, Health, ticket tab",
                 "⏎        open a ticket     esc  close it", "t        list / board", "n e d    new view, edit (or copy) the view, delete it",
                 "a        answer, in a mission ticket", "v h u x  acts: shown, never run",
                 "b f c    bet a pitch, freeze a release, ask changes to an outcome",
                 "r        rerun the failed jobs of a workflow run", "q        quit"]
        ow, oh = min(84, w - 4), len(lines) + 4
        win = curses.newwin(oh, ow, max(0, (h - oh) // 2), max(0, (w - ow) // 2))
        win.erase()
        frame(win, C["accent"])
        for i, line in enumerate(lines):
            put(win, 2 + i, 3, line, C["fg"] if i == 0 else C["dim"])
        win.noutrefresh()

    # ------------------------------------------------------------ the project picker
    def draw_picker(self, h, w):
        bw, bh = 26, len(PROJECTS) + 4
        win = curses.newwin(bh, bw, 4, 1)
        win.erase()
        frame(win, C["accent"], "Projects")
        for i, name in enumerate(PROJECTS):
            on = i == self.picker
            if on:
                put(win, 2 + i, 1, " " * (bw - 2), C["sel"])
            put(win, 2 + i, 2, G["check"] if name == PROJECT else " ", C["accent"] if not on else C["sel"])
            put(win, 2 + i, 4, name, C["fg"] if not on else C["sel"])
        win.noutrefresh()

    def key_picker(self, key):
        global PROJECT
        if key == 27:
            self.picker = None
        elif key in (curses.KEY_DOWN, ord("j")):
            self.picker = min(len(PROJECTS) - 1, self.picker + 1)
        elif key in (curses.KEY_UP, ord("k")):
            self.picker = max(0, self.picker - 1)
        elif key in (10, 13, curses.KEY_ENTER):
            PROJECT = PROJECTS[self.picker]
            self.picker = None
            self.toast = (f"project {PROJECT} (prototype: the same fake data)", time.time())

    # ------------------------------------------------------------ the view editor
    def editor_rows(self):
        ed = self.editor
        rows = [("name", None)]
        for field, values in VIEW_FIELDS[ed["page"]]:
            rows += [(field, v) for v in values]
        return rows

    def draw_editor(self, h, w):
        ed = self.editor
        rows = self.editor_rows()
        fields = VIEW_FIELDS[ed["page"]]
        bh = len(rows) + len(fields) * 2 + 7
        bw = min(56, w - 4)
        win = curses.newwin(min(bh, h), bw, max(0, (h - bh) // 2), max(0, (w - bw) // 2))
        win.erase()
        frame(win, C["accent"], ("Edit view" if ed["index"] is not None else "New view") + f" · {ed['page']}")
        y = 2
        for i, (field, value) in enumerate(rows):
            on = i == ed["cursor"]
            if field == "name":
                put(win, y, 3, "Name", C["dim"])
                box_attr = C["accent"] if on else C["faint"]
                put(win, y, 10, "[" + (ed["name"] + ("▏" if on else "")).ljust(bw - 15) + "]", box_attr)
                y += 2
                continue
            if value == dict(fields)[field][0]:
                y += 1
                put(win, y - 1, 3, {"diff": "DIFFICULTY"}.get(field, field.upper()), C["faint"])
            checked = value in ed["filter"].get(field, set())
            if on:
                put(win, y, 2, " " * (bw - 4), C["sel"])
            put(win, y, 4, G["boxed"] if checked else G["box"], (C["accent"] if checked else C["dim"]) if not on else C["sel"])
            put(win, y, 4 + len(G["box"]) + 1, value, C["fg"] if not on else C["sel"])
            y += 1
        put(win, min(bh, h) - 2, 3, "↑↓ move  space tick  ⏎ save  esc cancel", C["faint"])
        win.noutrefresh()

    def key_editor(self, key):
        ed = self.editor
        rows = self.editor_rows()
        field, value = rows[ed["cursor"]]
        if key == 27:
            self.editor = None
        elif key in (curses.KEY_DOWN,):
            ed["cursor"] = min(len(rows) - 1, ed["cursor"] + 1)
        elif key in (curses.KEY_UP,):
            ed["cursor"] = max(0, ed["cursor"] - 1)
        elif key in (10, 13, curses.KEY_ENTER):
            page = ed["page"]
            view = {"name": ed["name"].strip() or f"View {len(self.views[page]) + 1}",
                    "filter": {k: v for k, v in ed["filter"].items() if v}, "custom": True}
            if ed["index"] is None:
                self.views[page].append(view)
                self.cur[page] = len(self.views[page]) - 1
            else:
                self.views[page][ed["index"]] = view
            self.toast = (f"view {view['name']} saved", time.time())
            self.editor = None
        elif field == "name":
            if key in (curses.KEY_BACKSPACE, 127, 8):
                ed["name"] = ed["name"][:-1]
            elif 32 <= key < 0x110000:
                ed["name"] += chr(key)
        elif key == ord(" "):
            vals = ed["filter"].setdefault(field, set())
            vals.symmetric_difference_update({value})

    def act(self, key):
        t = self.stack[-1] if self.stack else self.selected()
        if not t:
            return
        obj, kind = t["obj"], t["kind"]
        cmd = None
        if kind == "mission" and obj["state"] == "human" and key in "vc":
            cmd = {"v": f"minifactory mission approve {obj['id']}   (merges PR #{PULLS.get(obj['id'], {}).get('number', '?')})",
                   "c": f"minifactory mission changes {obj['id']} \"<what to change>\""}[key]
        elif kind == "mission":
            cmd = {"v": f"minifactory mission ready {obj['id']}" if obj["state"] == "draft" else None,
                   "h": f"minifactory mission hold {obj['id']} \"<reason>\"",
                   "u": f"minifactory mission release {obj['id']}" if obj.get("held") else None,
                   "x": f"minifactory mission abandon {obj['id']}"}.get(key)
        elif kind == "decision" and obj["state"] == "proposed":
            cmd = {"v": f"minifactory decision accept {obj['id']}   (applies {len(obj['delta'])} entries"
                        + (f", authorizes {', '.join(obj['authorizes'])})" if obj["authorizes"] else ")"),
                   "x": f"minifactory decision reject {obj['id']} \"<why>\""}.get(key)
        elif kind == "research" and obj["state"] == "stale":
            cmd = {"r": f"minifactory research recheck {obj['id']}   (a session reruns it against its sources)"}.get(key)
        elif kind == "pitch":
            cmd = {"b": f"minifactory pitch bet {obj['id']}: writes a proposed decision; accepting it is the bet"
                   if obj["state"] == "shaped" else None,
                   "x": f"minifactory pitch drop {obj['id']} \"<why>\"" if obj["state"] != "bet" else None}.get(key)
        elif kind == "release":
            cmd = {"v": f"minifactory release cut {obj['id']}" if obj["state"] == "candidate" else None,
                   "f": f"minifactory release freeze {obj['id']}" if obj["state"] == "planned" else None}.get(key)
        elif kind == "optimization" and obj["state"] in ("proposed", "trial"):
            cmd = {"v": f"minifactory optimize trial {obj['id']}" if obj["state"] == "proposed" else f"minifactory optimize keep {obj['id']}",
                   "x": f"minifactory optimize dismiss {obj['id']} \"<why>\"" if obj["state"] == "proposed"
                   else f"minifactory optimize revert {obj['id']}"}.get(key)
        elif kind == "ticket":
            cmd = {"v": f"minifactory ticket accept {obj['id']}" if obj["status"] == "triage" else None,
                   "x": f"minifactory ticket wontdo {obj['id']} \"<why>\"",
                   "l": f"minifactory mission new --closes {obj['id']}" if obj["status"] == "backlog" else None}.get(key)
        elif kind == "initiative":
            cmd = {("draft", "p"): f"minifactory initiative plan {obj['id']}   (writes a proposed decision; accepting it plans it)",
                   ("planned", "s"): f"minifactory initiative start {obj['id']}",
                   ("active", "v"): f"minifactory initiative review {obj['id']}   (a session writes the review: measure, deliveries, cost)",
                   ("review", "v"): f"minifactory initiative achieved {obj['id']}"}.get((obj["state"], key))
            if key == "x" and obj["state"] not in ("achieved", "dropped"):
                cmd = f"minifactory initiative drop {obj['id']} \"<why>\""
        elif kind == "delivery":
            cmd = {("draft", "p"): f"minifactory delivery plan {obj['id']}   (writes a proposed decision; accepting it plans it)",
                   ("planned", "s"): f"minifactory delivery start {obj['id']}   (the author writes its missions)",
                   ("active", "v"): f"minifactory delivery review {obj['id']}   (a session checks the goal against what merged)",
                   ("review", "v"): f"minifactory delivery done {obj['id']}"}.get((obj["state"], key))
            if key == "x" and obj["state"] not in ("done", "abandoned"):
                cmd = f"minifactory delivery abandon {obj['id']} \"<why>\""
        elif kind == "checkrun" and obj["state"] == "failed":
            cmd = {"r": f"minifactory checks rerun {obj['mission']} --failed   (gh run rerun {obj['id'][1:]} --failed)"}.get(key)
        elif kind == "question" and obj["state"] == "assumed":
            cmd = {"c": f"minifactory question contradict {obj['id']} \"<answer>\""}.get(key)
        elif kind == "bench" and obj["state"] == "recommended":
            cmd = {"v": f"minifactory bench choose {obj['id']} \"{obj['recommend']['choice']}\"",
                   "x": f"minifactory bench drop {obj['id']} \"<why>\""}.get(key)
        elif kind == "sketch":
            cmd = {"v": f"minifactory sketch choose {obj['id']} <variant>" if obj["status"] == "in review" else None,
                   "l": f"minifactory mission link <MIS-ID> {obj['id']}"}.get(key)
        self.toast = ((f"would run: {cmd}   (prototype: nothing is run)" if cmd else "nothing to do here for that key"),
                      time.time())

    # ------------------------------------------------------------ loop
    def draw(self):
        global BACKDROP
        h, w = self.scr.getmaxyx()
        self.scr.erase()
        if h < 20 or w < 80:
            put(self.scr, 0, 0, "Make the terminal at least 80x20.", C["red"])
            self.scr.noutrefresh()
            curses.doupdate()
            return
        BACKDROP = bool(self.stack)
        nw = self.sidebar(h, w)
        shell = self.scr.derwin(h - 2, w - nw - 1, 1, nw)
        frame(shell, C["faint"])
        sh, sw = shell.getmaxyx()
        win = shell.derwin(sh - 3, sw - 4, 1, 2)
        self.content(win)
        if self.view != "home":
            rule(shell, 2, C["faint"])
        if not self.stack:
            if self.toast and time.time() - self.toast[1] < 4:
                put(shell, sh - 2, 3, self.toast[0], C["accent"])
            keys_line(self.scr, h - 1, nw + 2, [("1-0", "views"), ("<", "sidebar"), ("tab", "views"), ("↑↓←→", "move"),
                                               ("⏎", "open"), ("t", "list/board"), ("?", "help"), ("q", "quit")])
        BACKDROP = False
        self.scr.noutrefresh()
        if self.stack:
            self.ticket(h, w)
        if self.editor:
            self.draw_editor(h, w)
        if self.picker is not None:
            self.draw_picker(h, w)
        if self.help:
            self.help_box(h, w)
        curses.doupdate()

    def key_ticket(self, key):
        t = self.stack[-1]
        ntabs = {"mission": len(self.mission_tabs(t["obj"])) if t["kind"] == "mission" else 0, "session": 3,
                 "sketch": 2, "optimization": 1, "decision": 2, "research": 1, "drive": 2, "delivery": 2, "question": 1,
                 "feature": 2, "term": 1, "component": 1, "bench": 3,
                 "checkrun": len(self.check_tabs(t["obj"])) if t["kind"] == "checkrun" else 0, "ticket": 1, "initiative": 1, "pitch": 3, "release": 3, "cluster": 1}[t["kind"]]
        browsing = (t["kind"] == "drive" and t.get("tab", 0) == 0) or (t["kind"] == "mission" and t.get("tab") == 4) \
            or (t["kind"] == "session" and t.get("tab") == 1) or (t["kind"] == "sketch" and t.get("tab") == 1)
        if self.input is not None:
            if key in (10, 13, curses.KEY_ENTER):
                if t["kind"] == "bench":
                    cmd = f'minifactory bench feedback {t["obj"]["id"]} "{self.input}"'
                else:
                    q = t["obj"]["id"] if t["kind"] == "question" else t["obj"].get("needs")
                    cmd = f'minifactory answer {q} "{self.input}"'
                self.toast = (f"would run: {cmd}   (prototype: nothing is run)", time.time())
                self.input = None
            elif key == 27:
                self.input = None
            elif key in (curses.KEY_BACKSPACE, 127, 8):
                self.input = self.input[:-1]
            elif 32 <= key < 0x110000:
                self.input += chr(key)
            return
        if key == 27:
            self.stack.pop()
        elif key == 9:
            t["tab"] = (t.get("tab", 0) + 1) % ntabs
        elif key == curses.KEY_BTAB:
            t["tab"] = (t.get("tab", 0) - 1) % ntabs
        elif key in (curses.KEY_DOWN, ord("j")):
            t["sel"] = t.get("sel", 0) + 1
        elif key in (curses.KEY_UP, ord("k")):
            t["sel"] = max(0, t.get("sel", 0) - 1)
        elif browsing and t.get("nodes") and key in (10, 13, curses.KEY_ENTER, curses.KEY_RIGHT, curses.KEY_LEFT):
            path, _, is_dir, _ = t["nodes"][min(t.get("sel", 0), len(t["nodes"]) - 1)]
            shut = t.setdefault("shut", set())
            if t["kind"] == "mission" and key in (10, 13, curses.KEY_ENTER) and not is_dir:
                d = next(d for d in DRIVES if d["mission"] == t["obj"]["id"])
                self.stack.append({"kind": "drive", "obj": d, "tab": 0, "sel": t.get("sel", 0)})
            elif is_dir and key == curses.KEY_LEFT:
                shut.add(path)
            elif is_dir and key == curses.KEY_RIGHT:
                shut.discard(path)
            elif is_dir:
                shut.symmetric_difference_update({path})
            elif key == curses.KEY_LEFT and "/" in path:
                parent = path.rsplit("/", 1)[0]
                t["sel"] = next(i for i, n in enumerate(t["nodes"]) if n[0] == parent)
        elif key in (10, 13, curses.KEY_ENTER) and t["kind"] == "delivery" and t.get("tab") == 1 and t.get("flat"):
            self.stack.append({"kind": "mission", "obj": t["flat"][t.get("sel", 0) % len(t["flat"])], "tab": 0})
        elif key in (10, 13, curses.KEY_ENTER) and t["kind"] == "checkrun" and t.get("tab", 0) == 0:
            t["tab"] = 1
        elif key in (10, 13, curses.KEY_ENTER) and t["kind"] == "mission" and \
                self.mission_tabs(t["obj"])[t.get("tab", 0)] == "Checks" and t.get("flat"):
            self.stack.append({"kind": "checkrun", "obj": t["flat"][t.get("sel", 0) % len(t["flat"])], "tab": 0})
        elif key in (10, 13, curses.KEY_ENTER) and t["kind"] == "mission" and t.get("tab") == 2 and t.get("flat"):
            self.stack.append({"kind": "session", "obj": t["flat"][t.get("sel", 0) % len(t["flat"])]})
        elif key == ord("a") and t["kind"] == "bench" and t["obj"]["waiting"]:
            t["tab"] = 0
            self.input = ""
        elif key == ord("a") and t["kind"] == "question" and t["obj"]["state"] == "open":
            self.input = ""
        elif key == ord("a") and t["kind"] == "mission" and str(t["obj"].get("needs", "")).startswith("QST"):
            t["tab"] = 1
            self.input = ""
        elif key in (ord("v"), ord("h"), ord("u"), ord("x"), ord("b"), ord("f"), ord("c"), ord("l"), ord("r"),
                     ord("p"), ord("s")):
            self.act(chr(key))

    def key_main(self, key):
        # "<" and tab, not "[ ]": brackets need Option on a French Mac keyboard
        if key == ord("<"):
            self.focus = "nav" if self.focus == "content" else "content"
            self.nav = VIEWS.index(self.view)
            return
        if 0 <= key < 128 and chr(key) in DIGITS:
            self.view = DIGITS[chr(key)]
            self.focus = "content"
            return
        if self.focus == "nav":
            seen = [k for k in VIEWS if k not in NOTE_PAGE_TYPE or self.notes_open()]
            at = seen.index(VIEWS[self.nav]) if self.nav >= 0 else -1
            if key in (curses.KEY_DOWN, ord("j")):
                self.nav = VIEWS.index(seen[min(len(seen) - 1, at + 1)])
            elif key in (curses.KEY_UP, ord("k")):
                self.nav = VIEWS.index(seen[at - 1]) if at > 0 else -1
            elif key in (10, 13, curses.KEY_ENTER, curses.KEY_RIGHT) and self.nav == -1:
                self.picker = PROJECTS.index(PROJECT)
            elif key in (10, 13, curses.KEY_ENTER, curses.KEY_RIGHT):
                self.view = VIEWS[self.nav]
                self.focus = "content"
            if self.focus == "nav" and self.nav >= 0:
                self.view = VIEWS[self.nav]
            return
        v = self.view
        rk = self.row_key()
        board = self.is_board(v)
        if key in (curses.KEY_DOWN, ord("j")):
            self.row[rk] = min(max(0, self.rows_in_view() - 1), self.row.get(rk, 0) + 1)
        elif key in (curses.KEY_UP, ord("k")):
            self.row[rk] = max(0, self.row.get(rk, 0) - 1)
        elif key == curses.KEY_LEFT:
            if board and self.col[v] > 0:
                self.col[v] -= 1
            else:
                self.focus = "nav"
                self.nav = VIEWS.index(v)
        elif key == curses.KEY_RIGHT and board:
            ncols = len(self.COLUMNS[v])
            self.col[v] = min(ncols - 1, self.col[v] + 1)
        elif key in (9, curses.KEY_BTAB) and v == "production":
            self.prod_sec = (self.prod_sec + (1 if key == 9 else -1)) % len(PRODUCTION_SECTIONS)
        elif key in (9, curses.KEY_BTAB) and v == "health":
            self.sig_sec = (self.sig_sec + (1 if key == 9 else -1)) % len(HEALTH_SECTIONS)
            self.row["health"] = 0
        elif key in (9, curses.KEY_BTAB) and v == "architecture":
            self.arch_sec = (self.arch_sec + (1 if key == 9 else -1)) % len(ARCH_SECTIONS)
            self.row["architecture"] = 0
        elif key in (9, curses.KEY_BTAB) and v == "map":
            self.map_sec = (self.map_sec + (1 if key == 9 else -1)) % len(MAP_SECTIONS)
            self.row["map"] = 0
        elif key in (9, curses.KEY_BTAB) and v in self.views:
            step = -1 if key == curses.KEY_BTAB else 1
            self.cur[v] = (self.cur[v] + step) % len(self.views[v])
            self.row[v] = 0
            self.row.pop((v, self.col.get(v, 0)), None)
        elif key == ord("n") and v in self.views:
            self.editor = {"page": v, "index": None, "name": "", "filter": {}, "cursor": 0}
        elif key == ord("e") and v in self.views:
            cur = self.views[v][self.cur[v]]
            self.editor = {"page": v, "index": self.cur[v] if cur["custom"] else None,
                           "name": cur["name"] if cur["custom"] else f"{cur['name']} copy",
                           "filter": {k: set(vals) for k, vals in cur["filter"].items() if k != "_needs"},
                           "cursor": 0}
        elif key == ord("d") and v in self.views:
            cur = self.views[v][self.cur[v]]
            if cur["custom"]:
                self.views[v].pop(self.cur[v])
                self.cur[v] = 0
                self.toast = (f"view {cur['name']} deleted", time.time())
            else:
                self.toast = ("a default view cannot be deleted: e makes an editable copy", time.time())
        elif key == ord("t") and v in self.layout:
            self.layout[v] = "list" if self.layout[v] == "board" else "board"
        elif key in (10, 13, curses.KEY_ENTER) and v == "preferences":
            kind, arg = self.pref_rows()[min(self.row.get("preferences", 0), len(self.pref_rows()) - 1)]
            if kind == "theme":
                apply_theme(arg)
                self.toast = (f"theme {THEMES[arg][0]}", time.time())
            else:
                SETTINGS[kind] = not SETTINGS[kind]
        elif key in (10, 13, curses.KEY_ENTER) and v == "settings":
            kind, arg = self.settings_rows()[min(self.row.get("settings", 0), len(self.settings_rows()) - 1)]
            if kind == "gate":
                g = GATES[arg]
                if g[0] in FIXED_GATES:
                    self.toast = (f"{g[0]} stays human: no setting changes it", time.time())
                else:
                    g[1] = GATE_POLICIES[(GATE_POLICIES.index(g[1]) + 1) % len(GATE_POLICIES)]
            elif kind == "agent":
                role, model, effort = AGENTS[arg]
                AGENTS[arg] = (role, MODELS[(MODELS.index(model) + 1) % len(MODELS)], effort)
            else:
                name, value = FLOW[arg]
                self.toast = (f"would run: minifactory config set \"{name.lower()}\" <value>   (prototype)", time.time())
        elif key in (10, 13, curses.KEY_ENTER):
            t = self.selected()
            if t:
                t.setdefault("tab", 0)
                self.stack.append(t)
        elif key in (ord("v"), ord("h"), ord("u"), ord("x"), ord("b"), ord("l"), ord("r"), ord("p"), ord("s")):
            self.act(chr(key))

    def run(self):
        curses.curs_set(0)
        # Keys are read from a one-cell window, so reading never repaints the screen
        # over the ticket drawn on top of it.
        keys = curses.newwin(1, 1, 0, 0)
        keys.keypad(True)
        keys.timeout(1000)
        while True:
            start = time.time()
            self.draw()
            # aim at 30 frames a second on the animated home page and 12 elsewhere (the
            # spinners); every motion follows the clock, so a faster frame rate only makes
            # it smoother, never faster
            budget = 1 / 30 if self.view == "home" and not self.stack else 1 / 12
            keys.timeout(max(1, int((budget - (time.time() - start)) * 1000)))
            key = keys.getch()
            if os.environ.get("MF_DEBUG"):
                with open(os.environ["MF_DEBUG"], "a") as f:
                    f.write(f"{key} {self.view} {self.focus} {len(self.stack)}\n")
            if key == -1:
                continue
            if self.help:
                self.help = False
                continue
            if self.editor:
                self.key_editor(key)
                continue
            if self.picker is not None:
                self.key_picker(key)
                continue
            if self.input is None and key == ord("q"):
                return
            if self.input is None and key == ord("?"):
                self.help = True
                continue
            if self.stack:
                self.key_ticket(key)
            else:
                self.key_main(key)


def main(scr):
    init_colours()
    App(scr).run()


if __name__ == "__main__":
    os.environ.setdefault("ESCDELAY", "25")
    locale.setlocale(locale.LC_ALL, "")
    try:
        curses.wrapper(main)
    except KeyboardInterrupt:
        pass
