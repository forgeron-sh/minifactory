#!/usr/bin/env python3
"""Prototype of a Linear-style shell for `minifactory view`, on fake data.

Run:   python3 view-shell.py          Nerd Font icons (the terminal needs a Nerd Font)
       python3 view-shell.py --plain    Unicode only      --ascii   ASCII only

Keys
  1-9, 0     Home, Inbox, Initiatives, Missions, Sessions, Drives, Notebooks, Decisions, Questions; 0 Settings
  tab        move between the sidebar and the content
  ↑↓ / j k   move          ←→  columns       tab / shift-tab  ticket tabs
  ⏎          open          esc  close / back
  t          list / board  a    answer a question (in a ticket)
  v h u x    the acts of view: only shown, never run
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
    "draft": "◌", "ready": "○", "running": "◍", "review": "◉", "done": "●", "held": "‖",
    "problem": "✕", "needs": "◆", "check": "✓", "fail": "✗", "wait": "◆", "dot": "·",
    "on": "▮", "off": "▯", "box": "☐", "boxed": "☑", "decision": "◇", "file": "▤",
    "model": "◎", "drive": "▣", "dir_open": "▾", "dir_shut": "▸", "home": "⌂", "session": "▸", "note": "✎", "arrow": "›", "lane": "≡",
    "tl": "╭", "tr": "╮", "bl": "╰", "br": "╯", "h": "─", "v": "│", "lt": "├", "rt": "┤",
}
if ASCII:
    G.update({
        "draft": ".", "ready": "o", "running": "~", "review": "@", "done": "*", "held": "|",
        "problem": "x", "needs": "!", "check": "v", "fail": "x", "wait": "w", "dot": "-",
        "on": "#", "off": ".", "box": "[ ]", "boxed": "[x]", "decision": "<>", "file": "#",
        "model": "@", "drive": "D", "dir_open": "v", "dir_shut": ">", "home": "^", "session": ">", "note": "n", "arrow": ">", "lane": "=",
        "tl": "+", "tr": "+", "bl": "+", "br": "+", "h": "-", "v": "|", "lt": "+", "rt": "+",
    })

if NERD:
    # Font Awesome 4 and Octicons glyphs as Nerd Fonts patch them; Powerline caps for pills.
    G.update({
        "home": "\uf015", "needs": "\uf06a", "session": "\uf120", "drive": "\uf0a0",
        "decision": "\uf0e3", "note": "\uf02d", "model": "\uf0e7", "lane": "\uf0c9",
        "file": "\uf016", "dir_open": "\uf07c", "dir_shut": "\uf07b", "wait": "\uf059",
        "held": "\uf04c", "check": "\uf00c", "fail": "\uf00d", "branch": "\ue0a0",
        "merge": "\uf419", "commit": "\uf417", "host": "\uf108", "clock": "\uf017",
        "user": "\uf007", "cap_l": "\ue0b6", "cap_r": "\ue0b4", "bolt": "\uf0e7",
    })
else:
    G.update({"branch": "", "merge": G["check"], "commit": G["dot"], "host": G["home"], "clock": G["wait"],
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
    "reviewer": ["Reading mission and report.md", "Replaying checklist line 1", "cargo test -q: 6 passed",
                 "Checking the touches against the diff", "Writing review.md", "minifactory review valid"],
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
            "host": "laptop"}


SESSIONS = [
    ses("SES-0024", "MIS-0008", "coder", "running", start=NOW - 42, log="merge"),
    ses("SES-0026", "MIS-0010", "reviewer", "running", start=NOW - 31, log="reviewer"),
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

MISSIONS = [
    {"id": "MIS-0011", "title": "Parse command-line flags", "state": "draft", "lane": "full",
     "diff": "medium", "age": "4m", "needs": "to validate",
     "body": "Accept -l, -w and -c to print only the line, word or character count, in that order when several are given.",
     "milestones": [("MIL-0014", False, "Flag parser"), ("MIL-0015", False, "Help text")],
     "touches": ["src/main.rs", "src/args.rs"]},
    {"id": "MIS-0009", "title": "Shout: upper-case greeting", "state": "ready", "lane": "light",
     "diff": "low", "age": "12m", "note": "queued 1st",
     "body": "Add pub fn shout(name: &str) -> String returning the greeting in upper case, with unit tests.",
     "milestones": [("MIL-0012", False, "shout()")], "touches": ["src/lib.rs"]},
    {"id": "MIS-0012", "title": "Wrap long lines at 80 columns", "state": "ready", "lane": "full",
     "diff": "high", "age": "9m", "note": "queued 2nd", "model": "opus",
     "body": "Add an option --wrap N that wraps output lines at N columns, 80 by default.",
     "milestones": [("MIL-0016", False, "Wrapper"), ("MIL-0017", False, "CLI option")],
     "touches": ["src/lib.rs", "src/main.rs"]},
    {"id": "MIS-0008", "title": "Greet with Greetings", "state": "running", "lane": "light",
     "diff": "low", "age": "6m", "round": "merge round 1", "needs": "QST-0002",
     "body": 'Change greet in src/lib.rs to return "Greetings, <name>!" instead of "Welcome, <name>!", and update its tests.',
     "milestones": [("MIL-0008", True, "greet")],
     "fixes": [("FIX-0003", False, "Merge master into minifactory/MIS-0008")],
     "touches": ["src/lib.rs"]},
    {"id": "MIS-0003", "title": "Fix CRLF input", "state": "running", "held": "checks fail on merge",
     "lane": "light", "diff": "low", "age": "1h",
     "body": "Count CRLF as one line end in src/lib.rs, so that a file written on Windows gives the same counts.",
     "milestones": [("MIL-0005", True, "CRLF counted as one line end")], "touches": ["src/lib.rs"]},
    {"id": "MIS-0010", "title": "Count words in Unicode text", "state": "review", "lane": "full",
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
    MISSIONS.append({"id": i, "title": t, "state": "done", "lane": "light", "diff": "low", "age": age,
                     "hash": hsh, "body": f"Merged into {BRANCH} at {hsh}.", "milestones": [("MIL-x", True, t)],
                     "touches": ["src/lib.rs"]})

QUESTIONS = {"QST-0002": ("MIS-0008", "greet returns Yo or Greetings?",
                          "MIS-0007 (on master) made greet return 'Yo'; MIS-0008 makes it return 'Greetings'. "
                          "One function cannot return both. I recommend 'Yo': it is already merged.")}
QUESTION_LIST = [
    {"id": "QST-0002", "mission": "MIS-0008", "title": "greet returns Yo or Greetings?", "state": "open",
     "asked_by": "coder", "session": "SES-0023", "age": "3m", "answer": None,
     "body": QUESTIONS["QST-0002"][2]},
    {"id": "QST-0001", "mission": "MIS-0006", "title": "greet returns Hey or Howdy?", "state": "answered",
     "asked_by": "coder", "session": "SES-0015", "age": "2h", "answer": "Keep Howdy",
     "body": "MIS-0005 (on master) made greet return 'Hey'; MIS-0006 makes it return 'Howdy'. "
             "One function cannot return both. I recommend 'Hey': it is already merged."},
]
DECISIONS = [
    {"id": "DEC-0002", "title": "Invalid UTF-8 input is counted as bytes", "state": "proposed",
     "body": "A byte sequence that is not valid UTF-8 is counted byte by byte, never rejected, so wc-lite never fails on input."},
    {"id": "DEC-0001", "title": "std-only Rust library", "state": "accepted",
     "body": "No dependency. Every function has unit tests, run with cargo test."},
    {"id": "DEC-0003", "title": "Counts are printed on one line", "state": "superseded",
     "body": "Superseded by a later decision once flags chose what to print."},
    {"id": "DEC-0004", "title": "Use a third-party Unicode segmentation crate", "state": "rejected",
     "body": "Rejected: DEC-0001 keeps the library std-only."},
]
INITIATIVES = [
    {"id": "INI-0001", "title": "Greetings", "state": "active", "age": "2h",
     "body": "Everything greet says, and how it changes when two missions disagree.",
     "missions": ["MIS-0001", "MIS-0002", "MIS-0004", "MIS-0005", "MIS-0006", "MIS-0007", "MIS-0008", "MIS-0009"]},
    {"id": "INI-0002", "title": "Counting", "state": "active", "age": "1h",
     "body": "Lines, words and characters counted right, whatever the input.",
     "missions": ["MIS-0003", "MIS-0010"]},
    {"id": "INI-0003", "title": "Command line", "state": "planned", "age": "4m",
     "body": "Flags and output layout for people who live in a terminal.",
     "missions": ["MIS-0011", "MIS-0012"]},
]
INITIATIVE_STYLE = {"planned": ("○", "dim"), "active": ("◍", "yellow"), "done": ("●", "green")}


def initiative_of(mid):
    return next((i for i in INITIATIVES if mid in i["missions"]), None)


def progress(ini, width=10):
    ms = [mission(m) for m in ini["missions"]]
    done = sum(1 for m in ms if m["state"] == "done")
    k = round(done / max(1, len(ms)) * width)
    return G["on"] * k + G["off"] * (width - k), done, len(ms)


DECISION_STYLE = {"proposed": "accent", "accepted": "green", "superseded": "faint", "rejected": "red"}

# Saved views, as Linear's: each page has a few defaults and any number of the human's own.
VIEW_FIELDS = {
    "initiatives": [("state", ["planned", "active", "done"])],
    "missions": [("state", ["draft", "ready", "running", "review", "done"]), ("lane", ["light", "full"]),
                 ("diff", ["low", "medium", "high"])],
    "sessions": [("state", ["running", "waiting", "ended", "failed"]), ("role", ["coder", "reviewer", "fixer"])],
    "decisions": [("state", ["proposed", "accepted", "superseded", "rejected"])],
    "drives": [("scope", ["mission", "shared"]), ("state", ["active", "cleaned"])],
    "notebook": [("state", ["open", "fixed"]), ("kind", ["test", "chore", "docs"])],
    "questions": [("state", ["open", "answered"]), ("asked_by", ["coder", "reviewer", "fixer"])],
}
DEFAULT_VIEWS = {
    "initiatives": [("All", {}), ("Active", {"state": {"active"}}), ("Planned", {"state": {"planned"}}),
                    ("Done", {"state": {"done"}})],
    "missions": [("All", {}), ("Active", {"state": {"running", "review"}}), ("Backlog", {"state": {"draft", "ready"}}),
                 ("Needs you", {"_needs": {True}}), ("Done", {"state": {"done"}})],
    "sessions": [("All", {}), ("Running", {"state": {"running"}}), ("Waiting", {"state": {"waiting"}}),
                 ("Ended", {"state": {"ended"}}), ("Failed", {"state": {"failed"}})],
    "decisions": [("All", {}), ("Accepted", {"state": {"accepted"}}), ("Pending", {"state": {"proposed"}}),
                  ("Expired", {"state": {"superseded"}}), ("Rejected", {"state": {"rejected"}})],
    "drives": [("All", {}), ("Active", {"state": {"active"}}), ("Shared", {"scope": {"shared"}}),
               ("Cleaned", {"state": {"cleaned"}})],
    "notebook": [("All", {}), ("Open", {"state": {"open"}}), ("Fixed", {"state": {"fixed"}})],
    "questions": [("All", {}), ("Open", {"state": {"open"}}), ("Answered", {"state": {"answered"}})],
}
NOTES = [
    {"id": "NB-0003", "title": "greet's tests repeat the same three names", "state": "open", "kind": "test"},
    {"id": "NB-0002", "title": "Cargo.lock is not committed", "state": "open", "kind": "chore"},
    {"id": "NB-0001", "title": "README has no usage section", "state": "fixed", "kind": "docs"},
]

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
    {"id": "DRV-0001", "name": "notebook", "mission": None, "scope": "shared", "lifetime": "permanent",
     "layout": "free", "writers": "reviewer", "head": "e3f9c20", "state": "active",
     "files": {"NB-0001.md": ["README has no usage section", "status: fixed"],
               "NB-0002.md": ["Cargo.lock is not committed", "status: open"],
               "NB-0003.md": ["greet's tests repeat the same three names", "status: open"]},
     "saves": [("e3f9c20", "SES-0021", "at its end"), ("0b1d2e3", "SES-0006", "at its end")]},
    {"id": "DRV-0007", "name": "MIS-0007", "mission": "MIS-0007", "scope": "mission", "lifetime": "mission",
     "layout": "imposed", "writers": "coder, fixer", "head": "-", "state": "cleaned", "files": {},
     "saves": [("5aa61b0", "SES-0019", "at its end")]},
]

G["initiative"] = "\uf135" if NERD else ("▲" if not ASCII else "%")
# Two sections, named from the forge: the Workshop is where work is made, the Ledger is
# what the work leaves written down.
NAV = [("home", G["home"], "Home"), ("inbox", G["needs"], "Inbox"),
       (None, "", "Workshop"),
       ("initiatives", G["initiative"], "Initiatives"), ("missions", G["running"], "Missions"),
       ("sessions", G["session"], "Sessions"),
       (None, "", "Ledger"),
       ("drives", G["drive"], "Drives"), ("notebook", G["note"], "Notebooks"), ("decisions", G["decision"], "Decisions"),
       ("questions", G["wait"], "Questions"),
       (None, "", ""), ("settings", "\uf013" if NERD else ("◈" if not ASCII else "*"), "Settings")]
VIEWS = [n[0] for n in NAV if n[0]]

MISSION_COLUMNS = [("draft", "Draft"), ("ready", "Ready"), ("running", "In progress"),
                   ("review", "In review"), ("done", "Done")]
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
PAIRNO = {}
RICH = [True]


def apply_theme(i):
    """Recolour the accent, its pill and the ten-step gradient, live."""
    SETTINGS["theme"] = i
    _, _, rich_cols, basic = THEMES[i]
    cols = rich_cols if RICH[0] else basic
    for k in range(10):
        curses.init_pair(PAIRNO[f"g{k}"], cols[k], -1)
    curses.init_pair(PAIRNO["accent"], cols[6], -1)
    curses.init_pair(PAIRNO["p_accent"], cols[6], 236 if RICH[0] else -1)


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
    return G[m["state"]], {"draft": "dim", "ready": "dim", "running": "yellow", "review": "violet",
                           "done": "green"}[m["state"]]


def smark(s):
    # a live session spins
    spin = SPINNER[int(time.time() * 10) % len(SPINNER)] if not ASCII else G["running"]
    return {"running": (spin, "yellow"), "waiting": (G["wait"], "accent"),
            "ended": (G["check"], "green"), "failed": (G["fail"], "red")}[s["state"]]


def sdur(s):
    return elapsed(s["start"]) if s["state"] == "running" else s["dur"]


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
    for d in DECISIONS:
        if d["state"] == "proposed":
            items.append(("decision", d["id"], d["title"], "proposed", d))
    for m in MISSIONS:
        if m["state"] == "draft":
            items.append(("mission", m["id"], m["title"], "draft to validate", m))
        if m.get("held"):
            items.append(("mission", m["id"], m["title"], "held: " + m["held"], m))
    return items


def counts():
    running = sum(1 for m in MISSIONS if m["state"] in ("running", "review") and not m.get("held"))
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
        self.layout = {"missions": "board", "sessions": "board"}
        self.col = {"missions": 2, "sessions": 0}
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
        win = self.scr.derwin(h, nw, 0, 0)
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
        badge = {"questions": sum(1 for q in QUESTION_LIST if q["state"] == "open"), "inbox": needs, "initiatives": len(INITIATIVES), "missions": len(MISSIONS), "sessions": len(SESSIONS), "drives": len(DRIVES),
                 "decisions": len(DECISIONS), "notebook": sum(1 for n in NOTES if n["state"] == "open")}
        for key, glyph, name in NAV:
            if key is None:
                y += 1
                put(win, y, 2, name, C["faint"])
                y += 1
                continue
            on = key == self.view
            hl = self.focus == "nav" and self.nav >= 0 and VIEWS[self.nav] == key
            attr = C["sel"] if hl else (C["fg"] | curses.A_BOLD if on else C["dim"])
            if hl:
                put(win, y, 1, " " * (nw - 2), C["sel"])
            gs = C["accent"] if key == "inbox" and needs else attr
            put(win, y, 2, glyph, gs if not hl else C["sel"])
            put(win, y, 4, name, attr)
            n = badge.get(key)
            if n:
                put(win, y, nw - 2 - len(str(n)), str(n), C["accent"] if key == "inbox" else C["faint"])
            y += 1
        put(win, h - 3, 2, f"{G['running']} {running} running", C["yellow"])
        put(win, h - 2, 2, f"{G['ready']} {queued} queued", C["dim"])
        return nw

    # ------------------------------------------------------------ content views
    def content(self, win):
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
            its = [i for i in items if i["state"] == key]
            focus = ci == col and self.focus == "content"
            if kind == "sessions":
                g = {"running": G["running"], "waiting": G["wait"], "ended": G["check"], "failed": G["fail"]}[key]
            else:
                g = G[key]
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
        elif m["state"] == "ready":
            line, st = m.get("note", ""), "dim"
        else:
            line, st = f"merged {m['age']} ago", "faint"
        put(card, 3, 2, clip(line, iw), C[st])
        done = sum(1 for _, d, _ in m["milestones"] if d)
        foot = f"{bars(m['diff'])} {m['lane']}"
        if m["state"] != "done":
            foot += f" {G['dot']} {done}/{len(m['milestones'])}"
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
        return {"initiatives": INITIATIVES, "missions": self.ordered_missions(), "sessions": SESSIONS, "decisions": DECISIONS,
                "drives": DRIVES, "notebook": NOTES, "questions": QUESTION_LIST}[page]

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
        hint = "[ ] view   n new   e edit   d delete"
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
        pills.append((G["dot"], "green" if m["lane"] == "light" else "violet", m["lane"]))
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
                 [(G["dot"], DECISION_STYLE[d["state"]], d["state"]), (G["dot"], "dim", "architecture")], "")
                for d in self.items("decisions")]
        self.list_rows(win, "decisions", rows, top=5)

    def view_drives(self, win):
        self.topbar(win, "Drives")
        self.view_tabs(win, "drives")
        rows = []
        for d in self.items("drives"):
            size = sum(len("\n".join(c)) for c in d["files"].values())
            pills = [(G["dot"], "violet" if d["scope"] == "shared" else "dim", d["scope"]),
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

    def settings_rows(self):
        rows = [("theme", i) for i in range(len(THEMES))]
        rows += [("motion", None), ("backdrop", None)]
        return rows

    def view_settings(self, win):
        self.topbar(win, "Settings")
        h, w = win.getmaxyx()
        sel = self.row.get("settings", 0)
        y = 3
        put(win, y, 2, "THEME", C["faint"])
        y += 2
        for i, (kind, arg) in enumerate(self.settings_rows()):
            if kind == "motion":
                y += 1
                put(win, y, 2, "HOME PAGE", C["faint"])
                y += 2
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
        put(win, h - 1, 2, "⏎ apply   themes recolour the accent, the pills, the dither and the name", C["faint"])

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

    def view_initiatives(self, win):
        self.topbar(win, "Initiatives")
        self.view_tabs(win, "initiatives")
        rows = []
        for ini in self.items("initiatives"):
            g, gs = INITIATIVE_STYLE[ini["state"]]
            bar, done, total = progress(ini)
            ms = [mission(m) for m in ini["missions"]]
            pills = [(bar, "green" if done == total else "accent", f"{done}/{total}")]
            running = sum(1 for m in ms if live_of(m["id"]))
            if running:
                pills.append((G["running"], "yellow", f"{running} running"))
            needs = sum(1 for m in ms if m.get("needs") or m.get("held"))
            if needs:
                pills.append((G["needs"], "accent", f"{needs} need you"))
            rows.append((g, gs, ini["id"], ini["title"], pills, f"{ini['age']:>4}"))
        self.list_rows(win, "initiatives", rows, top=5)

    def view_questions(self, win):
        self.topbar(win, "Questions")
        self.view_tabs(win, "questions")
        rows = []
        for q in self.items("questions"):
            m = mission(q["mission"])
            open_ = q["state"] == "open"
            pills = [(mmark(m)[0], mmark(m)[1], m["id"]), (G["user"], "dim", q["asked_by"])]
            pills.append((G["needs"], "accent", "waits on you") if open_ else (G["check"], "green", q["answer"]))
            rows.append((G["wait"] if open_ else G["check"], "accent" if open_ else "green", q["id"], q["title"],
                         pills, f"{q['age']:>4}"))
        self.list_rows(win, "questions", rows, top=5)

    def view_notebook(self, win):
        self.topbar(win, "Notebooks")
        self.view_tabs(win, "notebook")
        kc = {"test": "yellow", "chore": "dim", "docs": "green"}
        rows = [(G["note"], "dim" if n["state"] == "fixed" else "fg", n["id"], n["title"],
                 [(G["dot"], kc[n["kind"]], n["kind"]), (G["dot"], "green" if n["state"] == "fixed" else "dim", n["state"])], "")
                for n in self.items("notebook")]
        self.list_rows(win, "notebook", rows, top=5)

    # ------------------------------------------------------------ selection
    def board_items(self, kind):
        cols, items = (MISSION_COLUMNS, self.items("missions")) if kind == "missions" else (SESSION_COLUMNS, self.items("sessions"))
        key = cols[self.col[kind]][0]
        return [i for i in items if i["state"] == key]

    def selected(self):
        v = self.view
        if v == "home":
            items = inbox()
            return self.ticket_for(items[min(self.row.get("home", 0), len(items) - 1)]) if items else None
        if v == "inbox":
            items = inbox()
            return self.ticket_for(items[min(self.row.get("inbox", 0), len(items) - 1)]) if items else None
        if v in ("missions", "sessions"):
            if self.layout[v] == "board":
                its = self.board_items(v)
                if not its:
                    return None
                it = its[min(self.row.get((v, self.col[v]), 0), len(its) - 1)]
            else:
                its = self.mission_list() if v == "missions" else self.session_list()
                if not its:
                    return None
                it = its[min(self.row.get(v, 0), len(its) - 1)]
            return {"kind": "mission" if v == "missions" else "session", "obj": it}
        if v in ("decisions", "drives", "initiatives", "questions"):
            its = self.items(v)
            if not its:
                return None
            return {"kind": v[:-1], "obj": its[min(self.row.get(v, 0), len(its) - 1)]}
        return None

    def ticket_for(self, item):
        kind, iid, _, _, obj = item
        if kind == "question":
            return {"kind": "mission", "obj": obj, "tab": 1}
        return {"kind": kind, "obj": obj}

    def rows_in_view(self):
        v = self.view
        if v in ("home", "inbox"):
            return len(inbox())
        if v in ("missions", "sessions") and self.layout[v] == "board":
            return len(self.board_items(v))
        if v in self.views:
            return len(self.items(v))
        return {"settings": len(self.settings_rows())}.get(v, 0)

    def row_key(self):
        v = self.view
        if v in ("missions", "sessions") and self.layout[v] == "board":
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
        names = ["Overview", "Activity", "Sessions", "Live", "Drive"]
        tabs(win, 5, 2, names, t.get("tab", 0))
        body = win.derwin(h - 9, mw, 7, 2)
        getattr(self, "mtab_" + names[t.get("tab", 0)].lower())(body, m, t)
        if side:
            self.mission_side(win, m, w - side - 1, side)
        keys = [("⏎", "send"), ("esc", "cancel")] if self.input is not None else \
            [("tab", "next tab"), ("↑↓", "select"), ("⏎", "open"), ("a", "answer"), ("h", "hold"), ("x", "abandon"), ("esc", "close")]
        keys_line(win, h - 1, 2, keys)

    def mtab_overview(self, win, m, t):
        h, w = win.getmaxyx()
        y = 0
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
        label = {"draft": "Draft", "ready": "Ready", "running": "In progress", "review": "In review",
                 "done": "Done"}[m["state"]]
        rows = [(g, gs, label + (" · held" if m.get("held") else ""), "fg")]
        if m.get("needs"):
            rows.append((G["needs"], "accent", "Waits on you", "accent"))
        rows += [(bars(m["diff"]), "dim", m["diff"].capitalize(), "fg"),
                 (G["model"], "violet", m.get("model", "sonnet"), "fg"),
                 (G["lane"], "dim", f"{m['lane']} lane", "fg")]
        if m.get("round"):
            rows.append((G["dot"], "violet", m["round"], "violet"))
        if m.get("hash"):
            rows.append((G["check"], "green", f"merged {m['hash']}", "fg"))
        ini = initiative_of(m["id"])
        if ini:
            rows.append((G["initiative"], INITIATIVE_STYLE[ini["state"]][1], ini["title"], "fg"))
        drv = next((d for d in DRIVES if d["mission"] == m["id"]), None)
        if drv:
            rows.append((G["drive"], "dim", f"{drv['id']} {G['dot']} {len(drv['files'])} files", "fg"))
        y = 3
        y += properties(win, y, x, w, rows) + 1
        y += properties(win, y, x, w, [(G["file"], "faint", f, "dim") for f in m["touches"]], "Touches") + 1
        properties(win, y, x, w, [(G["decision"], "accent", "DEC-0001 std-only Rust library", "dim")], "Decided")

    def ticket_session(self, win, t):
        s = t["obj"]
        h, w, side, mw = self.two_columns(win)
        g, gs = smark(s)
        self.crumb(win, ["Sessions", f"{s['id']}  {s['role']} of {s['mission']}"], g, gs)
        put(win, 3, 2, g, C[gs])
        put(win, 3, 4, f"{s['role'].capitalize()} of {s['mission']}", C["fg"] | curses.A_BOLD)
        names = ["Log", "Info"]
        tabs(win, 5, 2, names, t.get("tab", 0))
        body = win.derwin(h - 9, mw, 7, 2)
        if t.get("tab", 0) == 0:
            self.log(body, s, 0)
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
        tw = min(36, w // 3)
        for i, (path, name, is_dir, depth) in enumerate(nodes[: h - 1]):
            on = i == sel
            if on:
                put(win, i, 0, " " * (tw - 1), C["sel"])
            x = 1 + depth * 2
            if is_dir:
                put(win, i, x, G["dir_shut"] if path in shut else G["dir_open"], C["dim"] if not on else C["sel"])
                put(win, i, x + 2, clip(name + "/", tw - x - 3), (C["fg"] | curses.A_BOLD) if not on else C["sel"])
            else:
                put(win, i, x, G["file"], C["faint"] if not on else C["sel"])
                put(win, i, x + 2, clip(name, tw - x - 3), C["fg"] if not on else C["sel"])
        for y in range(h):
            put(win, y, tw, G["v"], C["faint"])
        path, name, is_dir, _ = nodes[sel]
        px = tw + 2
        if is_dir:
            n = sum(1 for f in d["files"] if f.startswith(path + "/"))
            put(win, 0, px, f"{path}/", C["fg"] | curses.A_BOLD)
            put(win, 1, px, f"{n} file{'s' if n != 1 else ''}  {G['dot']}  ⏎ fold", C["faint"])
            return
        put(win, 0, px, path, C["fg"] | curses.A_BOLD)
        put(win, 1, px, f"saved at {d['head']} by {d['saves'][0][1]}", C["faint"])
        for i, line in enumerate(d["files"][path][: h - 3]):
            put(win, 3 + i, px, f"{i + 1:>3}", C["faint"])
            put(win, 3 + i, px + 5, clip(line, w - px - 6), C["fg"])

    def ticket_question(self, win, t):
        q = t["obj"]
        h, w, side, mw = self.two_columns(win)
        open_ = q["state"] == "open"
        g, gs = (G["wait"], "accent") if open_ else (G["check"], "green")
        self.crumb(win, ["Questions", f"{q['id']}  {q['title']}"], g, gs)
        put(win, 3, 2, g, C[gs])
        put(win, 3, 4, clip(q["title"], mw - 2), C["fg"] | curses.A_BOLD)
        y = 5
        for line in textwrap.wrap(q["body"], mw - 4):
            put(win, y, 2, line, C["fg"])
            y += 1
        y += 1
        if open_:
            active = self.input is not None
            st = C["accent"] if active else C["faint"]
            b = box(win, y, 2, 3, mw - 2, st)
            text = (self.input + ("▏" if not ASCII else "_")) if active else f"Answer {q['id']}…   (a)"
            put(b, 1, 2, clip(text, mw - 8), C["fg"] if active else C["faint"])
        else:
            put(win, y, 2, "Answer", C["fg"] | curses.A_BOLD)
            put(win, y + 1, 2, q["answer"], C["green"])
        if side:
            m = mission(q["mission"])
            rows = [(g, gs, "Open" if open_ else "Answered", "fg"),
                    (mmark(m)[0], mmark(m)[1], f"{m['id']}  {m['title']}", "fg"),
                    (G["user"], "dim", f"asked by the {q['asked_by']}", "fg"),
                    (G["session"], "dim", q["session"], "fg"), (G["clock"], "dim", f"{q['age']} ago", "fg")]
            properties(win, 3, w - side - 1, side, rows)
        keys = [("⏎", "send"), ("esc", "cancel")] if self.input is not None else \
            ([("a", "answer"), ("esc", "close")] if open_ else [("esc", "close")])
        keys_line(win, h - 1, 2, keys)

    def ticket_initiative(self, win, t):
        ini = t["obj"]
        h, w, side, mw = self.two_columns(win)
        g, gs = INITIATIVE_STYLE[ini["state"]]
        self.crumb(win, ["Initiatives", f"{ini['id']}  {ini['title']}"], g, gs)
        put(win, 3, 2, g, C[gs])
        put(win, 3, 4, clip(ini["title"], mw - 2), C["fg"] | curses.A_BOLD)
        tabs(win, 5, 2, ["Overview", "Missions"], t.get("tab", 0))
        body = win.derwin(h - 9, mw, 7, 2)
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
                    (G["check"], "green", f"{done}/{total} merged", "fg"),
                    (G["running"], "yellow", f"{running} running", "fg")]
            if needs:
                rows.append((G["needs"], "accent", f"{needs} need you", "accent"))
            properties(win, 3, w - side - 1, side, rows)
        keys_line(win, h - 1, 2, [("tab", "next tab"), ("↑↓", "select"), ("⏎", "open mission"), ("esc", "close")])

    def ticket_drive(self, win, t):
        d = t["obj"]
        h, w, side, mw = self.two_columns(win)
        st = "fg" if d["state"] == "active" else "faint"
        self.crumb(win, ["Drives", f"{d['id']}  {d['name']}"], G["drive"], st)
        put(win, 3, 2, G["drive"], C[st])
        put(win, 3, 4, f"{d['id']}  {d['name']}", C["fg"] | curses.A_BOLD)
        names = ["Files", "History"]
        tabs(win, 5, 2, names, t.get("tab", 0))
        body = win.derwin(h - 9, mw, 7, 2)
        if t.get("tab", 0) == 0:
            self.browse(body, d, t)
        else:
            for i, (head, sid, how) in enumerate(d["saves"]):
                put(body, i * 2, 0, G["check"], C["green"])
                put(body, i * 2, 2, head, C["dim"])
                put(body, i * 2, 12, f"saved by {sid} {G['dot']} {how}", C["fg"])
        if side:
            rows = [(G["drive"], st, d["state"].capitalize(), "fg"),
                    (G["dot"], "violet" if d["scope"] == "shared" else "dim", f"{d['scope']} scope", "fg"),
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
        d = t["obj"]
        h, w, side, mw = self.two_columns(win)
        st = DECISION_STYLE[d["state"]]
        self.crumb(win, ["Decisions", f"{d['id']}  {d['title']}"], G["decision"], st)
        put(win, 3, 2, G["decision"], C[st])
        put(win, 3, 4, clip(d["title"], mw - 2), C["fg"] | curses.A_BOLD)
        y = 5
        for line in textwrap.wrap(d["body"], mw - 2):
            put(win, y, 2, line, C["fg"])
            y += 1
        if side:
            properties(win, 3, w - side - 1, side, [(G["decision"], st, d["state"].capitalize(), "fg"),
                                                     (G["dot"], "dim", "architecture", "fg")])
        keys = [("v", "accept"), ("x", "reject"), ("esc", "close")] if d["state"] == "proposed" else [("esc", "close")]
        keys_line(win, h - 1, 2, keys)

    # ------------------------------------------------------------ help and acts
    def help_box(self, h, w):
        lines = ["Minifactory shell prototype (fake data)", "",
                 "1-9 0    Home Inbox Initiatives Missions Sessions Drives Notebooks Decisions Questions, 0 Settings",
                 "tab      sidebar / content", "↑↓ j k   move        ←→  columns     tab ⇧tab  ticket tabs",
                 "⏎        open a ticket     esc  close it", "t        list / board", "[ ]      previous / next saved view", "n e d    new view, edit (or copy) the view, delete it",
                 "a        answer, in a mission ticket", "v h u x  acts: shown, never run", "q        quit"]
        ow, oh = min(64, w - 4), len(lines) + 4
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
        if kind == "mission":
            cmd = {"v": f"minifactory mission ready {obj['id']}" if obj["state"] == "draft" else None,
                   "h": f"minifactory mission hold {obj['id']} \"<reason>\"",
                   "u": f"minifactory mission release {obj['id']}" if obj.get("held") else None,
                   "x": f"minifactory mission abandon {obj['id']}"}.get(key)
        elif kind == "decision" and obj["state"] == "proposed":
            cmd = {"v": f"minifactory decision accept {obj['id']}", "x": f"minifactory decision reject {obj['id']}"}.get(key)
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
        shell = self.scr.derwin(h - 1, w - nw - 1, 0, nw)
        frame(shell, C["faint"])
        sh, sw = shell.getmaxyx()
        win = shell.derwin(sh - 3, sw - 4, 1, 2)
        self.content(win)
        if self.view != "home":
            rule(shell, 2, C["faint"])
        if not self.stack:
            if self.toast and time.time() - self.toast[1] < 4:
                put(shell, sh - 2, 3, self.toast[0], C["accent"])
            keys_line(self.scr, h - 1, nw + 2, [("1-0", "views"), ("tab", "sidebar"), ("↑↓←→", "move"),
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
        ntabs = {"mission": 5, "session": 2, "decision": 1, "drive": 2, "initiative": 2, "question": 1}[t["kind"]]
        browsing = (t["kind"] == "drive" and t.get("tab", 0) == 0) or (t["kind"] == "mission" and t.get("tab") == 4)
        if self.input is not None:
            if key in (10, 13, curses.KEY_ENTER):
                q = t["obj"]["id"] if t["kind"] == "question" else t["obj"].get("needs")
                self.toast = (f'would run: minifactory answer {q} "{self.input}"   (prototype: nothing is run)', time.time())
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
        elif key in (10, 13, curses.KEY_ENTER) and t["kind"] == "initiative" and t.get("tab") == 1 and t.get("flat"):
            self.stack.append({"kind": "mission", "obj": t["flat"][t.get("sel", 0) % len(t["flat"])], "tab": 0})
        elif key in (10, 13, curses.KEY_ENTER) and t["kind"] == "mission" and t.get("tab") == 2 and t.get("flat"):
            self.stack.append({"kind": "session", "obj": t["flat"][t.get("sel", 0) % len(t["flat"])]})
        elif key == ord("a") and t["kind"] == "question" and t["obj"]["state"] == "open":
            self.input = ""
        elif key == ord("a") and t["kind"] == "mission" and str(t["obj"].get("needs", "")).startswith("QST"):
            t["tab"] = 1
            self.input = ""
        elif key in (ord("v"), ord("h"), ord("u"), ord("x")):
            self.act(chr(key))

    def key_main(self, key):
        if key == 9:
            self.focus = "nav" if self.focus == "content" else "content"
            self.nav = VIEWS.index(self.view)
            return
        digit = "1234567890".find(chr(key)) if 0 <= key < 128 else -1
        if 0 <= digit < len(VIEWS):
            self.view = VIEWS[digit]
            self.focus = "content"
            return
        if self.focus == "nav":
            if key in (curses.KEY_DOWN, ord("j")):
                self.nav = min(len(VIEWS) - 1, self.nav + 1)
            elif key in (curses.KEY_UP, ord("k")):
                self.nav = max(-1, self.nav - 1)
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
        board = v in ("missions", "sessions") and self.layout[v] == "board"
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
            ncols = len(MISSION_COLUMNS if v == "missions" else SESSION_COLUMNS)
            self.col[v] = min(ncols - 1, self.col[v] + 1)
        elif key in (ord("]"), ord("f"), ord("[")) and v in self.views:
            step = -1 if key == ord("[") else 1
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
        elif key in (10, 13, curses.KEY_ENTER) and v == "settings":
            kind, arg = self.settings_rows()[min(self.row.get("settings", 0), len(self.settings_rows()) - 1)]
            if kind == "theme":
                apply_theme(arg)
                self.toast = (f"theme {THEMES[arg][0]}", time.time())
            else:
                SETTINGS[kind] = not SETTINGS[kind]
        elif key in (10, 13, curses.KEY_ENTER):
            t = self.selected()
            if t:
                t.setdefault("tab", 0)
                self.stack.append(t)
        elif key in (ord("v"), ord("h"), ord("u"), ord("x")):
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
