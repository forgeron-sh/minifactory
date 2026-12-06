# Report MIS-0209

## What was built

**Model (milestone 1).** `pitch.rs` holds the pitch `PIT-n`: a problem, an appetite, a solution, rabbit holes, no-gos, a proposed product delta in a few lines, the research and the requests it answers, an optional initiative. Its states are `idea → exploring → shaped → bet | dropped`, moved by `Explored`, `Shaped` (which carries the appetite, the solution and the rest, the first two required), `Bet` and `Dropped` (with a reason). `Bet` is refused to every command (`refused_by_append`): only accepting the bet decision writes it. A delivery may now have `Origin::Pitch(PIT-n)` and a list of the pitches a bet added to it (`DeliveryEvent::PitchAdded`, which needs an active delivery and a pitch not already added). A decision authorizes a bet with `Authorizes::Bet { pitch, into }`. A request moves `backlog → shaping` (`TicketEvent::Shaping`) when a pitch is written on it and `shaping → planned` (`TicketEvent::Bet`) with the bet; both are refused to every role by hand, like `Followed`.

**The bet (milestone 2).** The server refuses to create a bet decision unless the pitch is `shaped` and, with `into`, the delivery exists and is `active`. Writing a pitch moves the requests it names (they must exist and be in the backlog) to shaping in the same write. Accepting a bet decision is one write in `writer/pitch.rs`: the delivery is created (draft, numbered from the `DLV` counter, `origin = pitch`, title and goal from the pitch, its initiative) or gets `PitchAdded`, the pitch becomes `bet` with the decision and the delivery, and each request still in shaping becomes planned. Everything is judged before anything is stored, so a pitch dropped since the proposal, or a delivery no longer active, refuses the acceptance whole and the decision stays proposed. The CLI has `pitch {list,show,new,explore,shape,drop,bet}`; `bet` writes a proposed decision of kind `product` (template from the pitch, `--size`, `--into DLV-m`) and refuses before allocating a number when the pitch is not shaped.

## Choices

- The delta of a pitch is text. The bet decision does not carry Product drafts, because a pitch does not know the version of the entries it would change; a later decision, or MIS-0211's agent, writes them.
- A bet creates a draft delivery, as every delivery starts a draft (DEC-0063). The human plans and starts it as usual.
- A request that left shaping on its own when the bet is accepted is left as it is.
- `DeliveryEvent::status()` now answers an option, as the initiative's does, since adding a pitch moves no status.
- A new entity kind forces exhaustive matches in the readers, the search, the cache, the events source and the help; the recorded-event schema `dev.minifactory.pitch.recorded.v1` is registered.
- Touches were widened in `mission.md` for those files (no card, per Ely's standing authorization).

## Not done

- The sketch (`SKT`) and the fifth drive scope: milestone 1 of the mission text lists them, but the mission's own out of scope puts sketches in MIS-0210. Nothing here depends on them.
- The `product` agent, the Shaping page and the Inbox rows are MIS-0211.

## Checklist

- `pitch bet` on an exploring pitch is refused, on a shaped one it writes a proposed product decision naming the pitch: server test `a_bet_is_proposed_on_a_shaped_pitch_only`, CLI tests `a_bet_on_a_pitch_that_is_not_shaped_is_refused` and `a_bet_proposes_a_product_decision_and_accepting_it_creates_the_delivery`, model tests `only_a_shaped_pitch_is_bet`.
- Accepting with no target creates a delivery with `origin = pitch` and the pitch is `bet`; with `--into` on an active delivery it adds the pitch; on a draft delivery it is refused: server tests `accepting_a_bet_creates_a_delivery_that_originates_in_the_pitch`, `accepting_a_bet_into_an_active_delivery_adds_the_pitch`, `a_bet_into_a_delivery_that_is_not_active_is_refused`, `accepting_a_bet_whose_pitch_was_dropped_since_is_refused_whole`.
- A request in shaping linked to the pitch follows the delivery: server test `a_request_follows_its_pitch_into_shaping_and_the_delivery_into_planned`.
- Local gates: `cargo fmt`, tests of the model (956 pass), the server (all pass but the warehouse tests, which need the `duckdb` binary this container lacks) and the CLI (all pass but `every_builtin_view_answers_on_an_empty_warehouse`, same cause). Clippy and the rest are left to the CI.

## Tests removed

None. `a_trap_is_an_entity_kind_of_its_own_and_a_note_is_none` now expects 16 kinds, and `only_the_life_cycle_pairs_are_allowed` reads the status as an option.

## Fix round

The review found that dropping a pitch left its requests in shaping for good. A drop now sends them back to the backlog in the same write (`TicketEvent::Unshaped`). The server also refuses a bet decision that is not of kind product and a pitch that names a request twice. Tests: `dropping_a_pitch_gives_its_requests_back_to_the_backlog`, `a_bet_decision_must_be_of_kind_product_and_a_request_is_named_once`, `a_shaping_ticket_goes_back_to_the_backlog_when_its_pitch_is_dropped`. A pitch cannot be created with a drive, so the single creation path is the only one that moves requests.
