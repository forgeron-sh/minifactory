status: closed
tests commit: 78cfb52   code commit: 518e23e
counts: 2 new unit tests (1 replaces anything_else_is_the_human), 6 of 6 actor tests pass
ruling: the value is shown with Rust {:?} quoting; why: "", " coder" and "coder " stay visible; if wrong: a backslash escape in an odd value, cosmetic
ruling: from_env kept mapping a refusal to the human until milestone 2; why: changing its type forces every call site, which is milestone 2; if wrong: none, both commits are on the branch
surprise: require_human_accepts_the_human asserted the marker "human" passes a gate, the rule DEC-0012 reverses; evidence: src/actor.rs at 08a2820
next: none
