# The legacy repository

`forgeron-sh/minifactory-legacy` is the first Minifactory. It is read-only reference: nothing is copied from it without a mission that says what and why.

## Worth reading

- `crates/minifactory-store`: events as commits on `refs/minifactory/*`, appended by compare-and-swap, synced to one authority with a lease. The idea carries over, since everything now lives in refs. The code does not copy as is: it depends on the legacy `lifecycle::Event` and `GuardRefusal` types of `minifactory-model`.
- `crates/minifactory-model`: `schema.rs`, `graph.rs` and `corpus.rs` (entities and links) are the likely candidates.
- Legacy decisions DEC-0017 (state in git refs), DEC-0020 (online authority), DEC-0031 (a human confirms on `/dev/tty`) and DEC-0039 (mini-factory versus Fonderie) explain choices that still matter.

## Left behind

The frozen contract and checks, the tiers, the scoring grid and model routing, the hack detectors, resumable runs and the calibration. The direction replaces them with a reviewer that runs the checks itself (see `direction.fr.md`).

## Size, for planning

At the split: `minifactory-cli` about 21,800 lines, `minifactory-model` about 10,000 (about 2,500 of them lifecycle guards), `minifactory-store` about 3,300.

Spike note.
