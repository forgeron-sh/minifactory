+++
id = "DEC-0069"
title = "The Product is a current state kept in the store: an identity, a glossary of terms and features, changed only through deltas and guarded by product check"
status = "accepted"
kind = "architecture"
+++

## Context

Nothing in the store says what the product is now. A mission says what it changes; a decision says why; but "what does wc-lite do today, and what does a word mean here" is spread across both, and an agent reads each word of the product in its everyday sense.

The factory prototype holds this current state on a page first called Map, then Spec. On 2026-12-04 the human named it Product, and its parts Identity, Glossary and Features, with the glossary before the features.

## Choice

**Where.** The Product lives in the store, beside the decisions, not in the working tree. The product has one truth, not one per branch: what a branch proposes is the delta its decision and its mission carry. A release freezes it, which answers "what did v0.4 do". A file such as `PRODUCT.md` may be generated from it; it is a view, never the source.

**Identity.** The vision, who it is for, the problem, the principles (each as "we prefer the first over the second"), and the non-goals. One per project.

**Glossary.** A term (prefix `TRM`) says what a word means here and what it does not: "Word: a run between two Unicode word boundaries. Not a run between spaces." Each term lists the features that use it.

**Features.** A feature (prefix `FEAT`) has an outcome, its behaviours, what is out of scope, the terms it uses, the decisions that back it, the outcome checks that prove it, and its status: `proposed`, `building`, `live`, `deprecated` or `removed`.

**How it changes.** An accepted decision adds, changes or removes entries (DEC-0068). A mission declares its product delta (`+`, `~`, `-` on features), the reviewer checks it against the code, and the merge applies it: `proposed` → `building` while it runs, `live` when it merges with its outcome checks. Nothing else writes the Product.

**product check.** `minifactory product check` reports a `live` feature with no outcome check, a term no feature uses, and a feature that names no decision.

**What a session gets.** It is not loaded whole: context files do not raise agents' success rates and cost over 20% more (Gloaguen et al., arXiv 2602.11988). A session is given the identity in its prompt. The features and terms linked to its mission's paths are on disk under `.minifactory/product/`. The rest is a command away: `minifactory product context <path>`.

## Consequences

- The view shows the Product first under Knowledge, with three sections: Identity, Glossary, Features. It opens on Features, the part read most.
- A release's bump and the skeleton of its notes come from the product deltas of its missions (DEC-0077).
- The reviewer's skill gains the check of the mission's product delta against the code.
- Why a delta rather than editing the description: a description of "what is true now" rots silently. Most repositories carry stale references to code (Tan, Wagner and Treude), and 23% of AI configuration files do (Treude and Baltes, arXiv 2606.09090).
