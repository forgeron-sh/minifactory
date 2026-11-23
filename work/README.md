# work/

Decisions and missions of this repository, as plain files (DEC-0001). No CLI is needed to use them.

- `decisions/DEC-NNNN-<slug>.md`: TOML front matter between `+++` lines (`id`, `title`, `status`, `kind`), then Context, Choice, Consequences. `status` is `proposed`, `accepted`, `rejected` or `superseded`. Only a human changes it.
- `missions/MIS-NNNN-<slug>/mission.md`: one folder per mission. Front matter: `id`, `title`, `status` (`draft`, `ready`, `running`, `review`, `done`, `problem`), `lane` (`light` or `full`, see `FLOW.md`), `difficulty`, `model`, `decided` (decisions it relies on), `context` (documents to read), `touches` (paths it may change), `drives` (drives it creates or uses, with the access it needs). Then Objective, Milestones, Checklist. The folder also holds the `report.md` written at the end.
