# work/

Decisions and missions of this repository, as plain files (DEC-0001). No CLI is needed to use them.

- `decisions/DEC-NNNN-<slug>.md`: TOML front matter between `+++` lines (`id`, `title`, `status`, `kind`), then Context, Choice, Consequences. `status` is `proposed`, `accepted`, `rejected` or `superseded`. Only a human changes it. A superseded decision names what replaced it in `superseded_by`; an accepted decision that later ones changed in part lists them in `amended_by`.
- `missions/MIS-NNNN-<slug>/mission.md`: one folder per mission. Front matter: `id`, `title`, `status` (`draft`, `ready`, `running`, `review`, `done`, `problem`), `difficulty`, `model`, `decided` (decisions it relies on), `context` (documents to read), `touches` (paths it may change), `drives` (drives it creates or uses, with the access it needs). Then Objective, Scope, Milestones, Checklist, Notes for the coder (template: `.claude/skills/write-mission/references/mission-template.md`). The folder also holds the coder's `notes/` and `report.md`, the reviews (`review.md`, `review-N.md`), the fix briefs (`fix-brief-N.md`) and the fix rounds (`fix-round-N.md`).
- `FLOW.md`: how a mission is run. `prompts/`: the launch prompts. `flow-log.md`: one row per mission. `notebook/`: the findings kept from reviews.
