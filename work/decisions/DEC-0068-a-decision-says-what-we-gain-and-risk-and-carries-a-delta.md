+++
id = "DEC-0068"
title = "A decision says in plain words what we gain, what we risk and how big it is; it carries a delta of the entries it writes, applied when it is accepted; only a decision authorizes a bet"
status = "proposed"
kind = "process"
+++

## Context

A decision today is a text: context, choice, consequences. Two things are hard with it. Reading it fast is hard, because what it buys and what it costs are spread through the prose. And what it changes in the current state of the project is left to someone to do afterwards. The Product and the Architecture (DEC-0069, DEC-0070) then say things no decision backs, and `architecture check` reports a library "backed by research, not by a decision".

On 2026-12-04 the human asked for three things. A decision should say what we gain, what we risk and an estimated size, from a template, so it can be described quickly in common language. Its linked entries (an architecture choice, a library, a feature) should be drafted with it and added when it is accepted. And it should trace the moves that matter, without everything having to go through a decision: a bet on a pitch is one such move, and only a decision may authorize it.

## Choice

**The template.** Every decision has, besides `id`, `title` and `status`:

- `kind`: `product`, `architecture` or `process`;
- what is decided, in one or two sentences;
- `gain`: what we gain;
- `risk`: what we risk;
- `size`: `XS`, `S`, `M`, `L` or `XL`, with what it means here ("1 mission, light lane");
- `review_if`: the condition that would make it wrong;
- `from`: what it came from (a pitch, a bench, a question, a ticket, the human);
- optional context, alternatives and consequences in prose, for a decision that needs them.

**The delta.** A decision may carry drafts of entries of the Product and the Architecture: `+` adds one, `~` changes one, `-` removes one. Accepting the decision applies its delta in the same write.

- An entry the delta adds or changes says which decision wrote it.
- A feature the delta adds is `proposed`. A merged mission turns it `live`, with the evidence of its outcome check. A mission never adds an entry.
- Each draft names the version of the entry it was written on. If another accepted decision changed that entry since, accepting is refused and the decision goes back to draft, to be rewritten on the current entry.
- Superseding a decision undoes nothing. The new decision carries the inverse delta, written out.

**What it traces.** Not every change is a decision. A decision traces a move that matters, and some moves require one:

- the plan of an initiative: `minifactory initiative plan` writes a proposed decision that authorizes moving it from `draft` to `planned` (DEC-0063);
- a bet on a pitch: `minifactory pitch bet` writes a proposed decision of kind `product` that authorizes the bet; accepting it is the bet;
- the end of a bench (DEC-0075);
- a question whose answer binds future work (DEC-0066).

Accepting a decision stays a human gate (DEC-0010).

## Consequences

- This amends DEC-0063 on one point: the bet is no longer the activation of a delivery but the acceptance of the decision that authorizes it. Accepting that decision creates the delivery, or adds the pitches to an active one. A delivery the steward gathers is still activated by a human, as DEC-0063 says.
- The decision view has two tabs: the decision in plain words, and its delta grouped by page.
- The list of decisions shows each one's kind, size and what it authorizes.
- `architecture check` and `product check` report an entry that names no decision only when its kind of entry requires one: a library, a tool, a convention, a feature.
- This repository's own decisions keep their format (DEC-0001). The template is for the projects Minifactory runs, and this repository may adopt it by a later decision.
