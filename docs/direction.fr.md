# Minifactory : direction

Document de direction, en français. Les décisions de `work/decisions/` en sont tirées. Quand il contredit une décision acceptée, la décision l'emporte.

## Résumé

Minifactory est une usine à produit menée par des agents. Elle ne se contente pas d'exécuter des missions : elle garde ce qui est vrai du produit et de son architecture, trouve et façonne le travail suivant, livre chaque mission par une pull request que la CI vérifie, et se mesure elle-même pour s'améliorer. Tu restes la seule porte pour les choix qui comptent.

La direction tient en neuf idées :

1. **Une hiérarchie du travail** : Initiative (stratégie) > Pitch (proposition) > Delivery (livrable) > Mission (exécution) > Ticket (unité de travail) (DEC-0063).
2. **Une mission passe par une pull request** : GitHub Actions lance les checks, un échec revient au coder, une review valide fusionne. Il n'y a plus de lanes : les checks exécutent le code, la review lit le diff (DEC-0064, DEC-0085).
3. **La review est un pipeline** : des programmes vérifient ce qu'ils peuvent, des finders proposent, un vérificateur par finding confirme, et le verdict découle de ce qui est confirmé (DEC-0086).
4. **Le travail à faire est un ticket**, questions comprises. Les notes sont retirées (DEC-0065 à DEC-0067).
5. **Le savoir est un état courant dans le store** : le Product, l'Architecture et la Research. Il ne change que par des deltas, cite le code dont il parle et est vérifié à chaque changement (DEC-0068 à DEC-0071, DEC-0089).
6. **La découverte avant le code** : pitches, sketches et bench préparent les décisions avant qu'une mission existe (DEC-0072, DEC-0075).
7. **L'usine se mesure** : un entrepôt local d'événements bruts, une télémétrie exacte puis classée, Health et Cost, un optimizer qui propose des diffs jugés sur rejeu, des rapports de friction triés par une inspection (DEC-0073, DEC-0087 à DEC-0091).
8. **Les portes humaines sont réglées par politique**, mais trois restent toujours humaines : accepter une décision, couper une release, accepter un risque (DEC-0074).
9. **L'état de l'usine vit sur un serveur, l'exécution sur des runners** : un déploiement Cloudflare par projet porte tout l'état et la coordination, synchronisé en direct façon Linear ; le code reste sur GitHub ; chaque session tourne sur un runner, sur ta machine, dans le cloud de Claude ou ailleurs (DEC-0100 à DEC-0103).

La garantie qu'on affaiblit : le reviewer ne lance plus rien. Les checks de la CI sont le seul contrôle par exécution, et un défaut que seule l'exécution montre et qu'aucun check ne couvre passe la review. La réponse est un check, pas un reviewer qui exécute du code.

## Point de départ

Le premier Minifactory (`minifactory-legacy`) protégeait contre la triche des agents par des tests écrits avant le travail et figés par hash, ce qui coûtait beaucoup de mécanique. La mini-usine en a gardé l'essentiel sous une forme légère : une mission validée par un humain, un coder suivi jalon par jalon par le CLI, un reviewer indépendant, des rondes de correction, des drives sauvegardés dans des refs git.

Cette base reste. Ce qui change, c'est l'ambition : l'usine ne reçoit plus seulement des missions écrites à la main. Elle tient le produit à jour, propose le travail suivant, et apprend de ses propres échecs.

## La hiérarchie du travail

| Niveau | Préfixe | Ce que c'est | Cycle de vie |
| --- | --- | --- | --- |
| Initiative | `INI` | un résultat visé sur une période, avec une mesure, une cible et la valeur courante | `draft` → `planned` → `active` → `review` → `achieved`, ou `dropped` |
| Pitch | `PIT` | une proposition façonnée avant toute mission, à la Shape Up | `idea` → `exploring` → `shaped` → `bet`, ou `dropped` |
| Delivery | `DLV` | un groupe de missions sous un but, avec un drive à sa portée | `draft` → `planned` → `active` → `review` → `done`, ou `abandoned` |
| Mission | `MIS` | l'exécution, une pull request | `in progress` → `checks` → `in review` → `human` → `done` |
| Ticket | `DEF`, `ALR`, `RSK`, `DBT`, `TSK`, `REQ`, `QST` | une unité de travail à faire | `triage` → `backlog` → `planned` → `in progress` → `done`, ou `won't do` |

- Une initiative ou une delivery passe en `planned` seulement par une décision acceptée (DEC-0068). La démarrer est une porte humaine.
- Un pitch ne contient jamais de missions. Parier sur un pitch, c'est accepter la décision qui autorise le pari : elle crée une delivery ou ajoute le pitch à une delivery active.
- Le steward propose des deliveries en brouillon à partir des tickets qu'il regroupe, jamais d'initiative (DEC-0051, DEC-0063).
- Ce que DEC-0048 appelait une initiative est une delivery. La portée `initiative` des drives devient `delivery`.

## Le flow d'une mission

Une mission, validée par un humain, traverse les rôles `author`, `coder`, `reviewer` et `fixer`.

1. **Auteur.** Il écrit la mission : l'objectif, les jalons, une checklist de ce qui doit être vrai à la fin, les `touches`, les tickets qu'elle `closes`, son delta produit, la difficulté et le modèle. Il n'y a pas de lane. Tu la valides.
2. **Coder.** Il traite les jalons dans l'ordre, les tests de chaque jalon commités avant son code. Le CLI enregistre chaque étape et refuse le désordre (DEC-0003).
3. **Pull request.** Quand le coder a fini, minifactory pousse la branche et ouvre une pull request, une par mission, avec le label `minifactory`. Le corps reprend les jalons, les tickets fermés, le delta produit et chaque ronde de fix.
4. **Checks.** Le workflow GitHub Actions du projet tourne sur le résultat fusionné (`refs/pull/N/merge`). Un échec renvoie la mission au coder comme une ronde de fix, avec les jobs en échec et la fin de leurs logs. Aucun agent ne lit l'échec avant lui.
5. **Review.** Elle démarre seulement quand les checks passent à la tête de la pull request. Elle ne lance rien (voir plus bas).
6. **Fix.** Un verdict `not valid` ouvre une ronde : le coder pour les rondes 1 et 2, un fixer neuf pour la ronde 3. Après la ronde 3, la mission s'arrête avec une entrée dans l'Inbox (DEC-0021).
7. **Fusion.** Un verdict valide fait fusionner la pull request par squash, via l'API GitHub. Si la mission passe par l'état `human` (la mission, son pitch, la politique du projet ou un agent le demande), c'est ton approbation qui fusionne. Un conflit ouvre une ronde de merge (DEC-0042).

| Étape déclarée | Ce que le CLI enregistre | Ce qu'il refuse |
| --- | --- | --- |
| Début d'un jalon | le jalon en cours | un deuxième jalon ouvert en même temps |
| Tests écrits | le hash des fichiers de test | passer à l'implémentation sans cette étape |
| Implémentation terminée | le hash de l'arbre | clôturer sans avoir écrit les tests |
| Jalon terminé | un événement daté | commencer le jalon suivant avant cette clôture |
| Début et fin d'un retour de review | le retour traité | clôturer la ronde avec un retour non traité |

## La review

Les checks exécutent le code : format, lint avec les warnings refusés, tests, et les tests de concurrence cinq fois de suite pour qu'un test instable fasse échouer le run plutôt qu'une review. Ce que les checks couvrent n'est jamais un finding.

La review lit, en sept étapes (DEC-0086) :

1. **Porte** (programme) : les checks sont verts à la tête, et le diff a changé depuis la dernière review.
2. **Contrôle de mission** (programme, un job des checks) : `minifactory check mission` vérifie que chaque fichier changé est dans `touches`, que les tests de chaque jalon précèdent son code, qu'aucun test n'est retiré ni ignoré, et que chaque dépendance ajoutée a sa raison.
3. **Pack de contexte** (programme) : le diff, la mission, `CLAUDE.md` et les décisions lus depuis la base (une mission ne change pas les règles qui la jugent), le run des checks, les appelants du code changé, les findings précédents, les tickets que tu as refusés sur ces fichiers.
4. **Finders** (sessions en parallèle) : un finder *contrat* (checklist, rapport, règles sans lint) et un finder *défauts* (résultats faux, paniques, blocages, données perdues, entrées dangereuses), lancé une à trois fois selon la difficulté, sans le rapport du coder.
5. **Vérificateurs** (une session par finding) : confirmé, réfuté ou incertain, avec la preuve. Un défaut confirmé vient avec le test qui le montre.
6. **Verdict** (programme) : un finding confirmé qui passe les quatre tests du skill bloque, un artefact manquant est une corvée, le reste devient un ticket en `triage`.
7. **Re-review** : sur le diff du fix seulement. Un nouveau finding hors de ce diff est un ticket, jamais un blocage.

Une review dont un finder ou un vérificateur a échoué est `incomplete` : relancée une fois, puis envoyée à l'humain, jamais `valid`.

## Les tickets et les questions

Un ticket est du travail à faire, d'un type parmi bug (`DEF`), incident (`ALR`), risque (`RSK`), dette (`DBT`), tâche (`TSK`), demande (`REQ`) et question (`QST`) (DEC-0065).

- Tout ticket écrit par un agent ou un utilisateur commence en `triage`. Le passer en `backlog` ou `won't do` est une porte : toi, ou le steward si la politique du projet le permet.
- `planned`, `in progress` et `done` ne se règlent jamais à la main : ils suivent la mission qui déclare fermer le ticket, comme un commit qui dit `Fixes #12`.
- Depuis le backlog, trois chemins : une mission pour un petit travail, une delivery que le steward regroupe pour un travail profond, un pitch pour une demande produit.

Une question est un ticket (DEC-0066). Elle va d'abord à l'agent qui peut répondre depuis le dossier (l'auteur pour une mission, le rôle produit pour un pitch), puis à toi seulement s'il ne peut pas. Une question non bloquante dit ce que l'agent suppose ; passé un délai, elle devient `assumed` et le travail continue. La fermer dit où va la réponse : locale à la mission, une décision, un terme ou une feature du Product, une convention ou un piège de l'Architecture, ou un ticket. Ainsi la session suivante ne repose pas la question.

Les notes n'existent plus (DEC-0067) : un piège (`TRP`) devient une entrée de l'Architecture, la recherche et la veille deviennent de la Research, une note libre devient un fichier dans le drive de sa portée.

## Le savoir

**Les décisions** disent en clair ce qu'on gagne, ce qu'on risque et la taille du pari (`gain`, `risk`, `size`, `review_if`, `from`). Elles portent un delta des entrées du Product et de l'Architecture (`+`, `~`, `-`), appliqué quand tu les acceptes. Seule une décision autorise un pari ou un plan (DEC-0068). Les décisions de ce dépôt gardent leur format (DEC-0001).

**Le Product** est un état courant dans le store, pas dans l'arbre (DEC-0069) : une identité (vision, pour qui, problème, principes, non-objectifs), un glossaire de termes (`TRM`) et des features (`FEAT`) avec leur résultat attendu, leurs comportements, leurs checks de résultat et leur statut. Une mission déclare son delta produit, le reviewer le vérifie contre le code, la fusion l'applique. `minifactory product check` signale une feature live sans check de résultat, un terme inutilisé, une feature sans décision.

**L'Architecture** est aussi un état courant (DEC-0070), en six sections : composants (`CMP`), conventions (`CNV`), pièges (`TRP`), bibliothèques et outils sur un radar (`adopt`, `trial`, `assess`, `hold`), tiers. `minifactory architecture check` signale un chemin disparu, une bibliothèque sans décision, une dépendance non listée, une convention que seule la review fait respecter et qu'elle a trouvée cassée trois fois.

**La Research** (`RES`) est une trouvaille avec ses sources, la date de sa dernière vérification et ce qu'elle nourrit. Elle devient `stale` avec le temps ou quand une source change ; une veille est une recherche de type `watch`, tenue à jour (DEC-0071).

**Le savoir cite le code et se vérifie à chaque changement** (DEC-0089). Chaque entrée porte ses citations (chemins, symboles, plages avec un hash) et sa provenance. Les checks signalent une citation cassée, la review vérifie qu'un diff ne rend pas une entrée fausse sans la corriger, et une entrée dont les citations échouent n'est pas injectée. Une entrée remplacée reçoit une fin, elle n'est jamais effacée. Ce que le code dit est dérivé, pas stocké.

**Ce qu'une session reçoit** : pas tout le savoir, qui coûte plus de 20 % de plus sans améliorer le taux de réussite. Elle reçoit l'identité, puis un brief court des termes, conventions, pièges et composants des chemins de sa mission (`minifactory context`), sous un budget de tokens.

## La découverte

- **Pitch** : le problème, l'appétit (ce que ça vaut, pas ce que ça coûte), la solution au niveau d'une esquisse, les pièges et les non-objectifs, le delta produit proposé, sa recherche et ses sketches (DEC-0072).
- **Sketch** (`SKT`) : un espace pour penser une idée avant le code, avec ses variantes côte à côte (prototype, maquette ou dessin). Tu choisis une variante. C'est un drive de portée `sketch`.
- **Bench** (`BEN`) : un pipeline de décision rationnelle (DEC-0075). Cadrer, chercher, comparer, essayer chaque option sur la même petite tâche, puis un atelier en boucle avec toi (dans la vue, en ligne de commande, ou depuis ton propre Claude avec `minifactory bench workshop`) jusqu'à ce que tu sois satisfait. Il finit par une décision proposée dont le delta écrit ce que le choix implique.

## Les releases

Une release rassemble des deliveries et des missions et passe par `planned` → `frozen` → `candidate` → `released` (DEC-0077). Son bump et le squelette de ses notes viennent des deltas produit de ses missions et des tickets fermés. Une candidate lance tous les checks de résultat du Product sur son commit exact. Couper une release est une porte qui reste humaine ; l'usine écrit ensuite le tag et la release GitHub, et le Product est figé à cette version.

## Les drives

Un drive est un vrai dossier dans l'espace de travail, sauvegardé sur le serveur du projet, dans R2 (DEC-0004, DEC-0100). L'agent y lit et écrit avec `ls`, `cat` et `grep`, sans connaître le CLI. `run` le sauvegarde dès que l'écriture s'arrête, et toujours à la fin (DEC-0020). Une écriture de drive n'est pas un changement d'état : un envoi qui échoue ne bloque jamais l'agent.

| Portée | Lié à | Durée de vie |
| --- | --- | --- |
| `project` | le dépôt | permanent |
| `delivery` | une delivery | jusqu'à sa fin, puis nettoyé |
| `mission` | une mission | nettoyé par l'humain une fois la mission finie (DEC-0014) |
| `session` | une session d'agent | nettoyé avec sa mission |
| `sketch` | un sketch | jusqu'à son archivage |

Chaque drive est créé avec ce qu'il sert (DEC-0052), a un plafond de taille (DEC-0018), peut contenir des images, jamais de secrets. Un drive contient du matériel de travail, pas du savoir que l'usine garde vrai : celui-là va dans le Product, l'Architecture ou la Research.

## Contenu dans l'arbre ou dans le store

Le critère : est-ce que ça doit suivre le code, ou être identique partout maintenant ?

| Famille | Exemples | Où |
| --- | --- | --- |
| Exécuté contre le code | checks, tests, skills, règles d'alerte, workflow de CI | arbre git |
| État courant | Product, Architecture | store |
| Pourquoi | décisions | store |
| Preuve | Research | store |
| Travail | initiatives, pitches, deliveries, missions, tickets, releases, sketches, benches, runs de checks | store |
| Réglages | les réglages de l'usine, les politiques de portes | store |
| Préférences d'une personne | thème, icônes | `view.toml`, jamais dans le store |
| Généré | `AGENTS.md` (`minifactory agents file`), et éventuellement `PRODUCT.md` ou `CLAUDE.md` | arbre git, jamais édité à la main |

Le store, c'est le serveur du projet (DEC-0100) : un Durable Object Cloudflare avec SQLite garde chaque entité avec ses événements et son instantané, sous un identifiant global et séquentiel par type qu'il attribue lui-même (DEC-0009). Il refuse toute écriture que `minifactory-model`, compilé en wasm, refuse. Le CLI passe par un trait de store : l'ancien store en refs git ne sert plus qu'à importer un projet existant et à exporter un projet (bundle git et JSONL de chaque événement), pour qu'aucun projet ne soit enfermé. Les mesures qui ont mené là sont dans `docs/research/21-git-refs-limits-and-a-factory-server.md`.

Ce dépôt-ci ne fonctionne pas sur ce système (pas de dogfooding) : ses décisions et missions sont des fichiers dans `work/` (DEC-0001).

## L'usine se mesure

**Un entrepôt local d'événements bruts** (DEC-0090). Tout ce que l'usine voit y entre par des sources déclarées (`cli`, `checks`, `claude-code`, `git`, `transcript`, `report`, puis des sources extérieures au besoin), dans une seule enveloppe CloudEvents. Rien n'est filtré à l'entrée sauf les secrets, masqués. Chaque vue, chaque taux et chaque alerte est une requête sur cet entrepôt ; une alerte est une règle dans un fichier.

**La télémétrie** (DEC-0087) compte d'abord ce qui est exact (phases et minutes, rondes, échecs de checks, refus, questions, portes humaines, tokens et coût), puis classe tes messages aux agents en correction, recadrage, répétition et frustration, selon une grille versionnée dont la précision est mesurée chaque mois sur un échantillon que tu étiquettes. Un signal classé n'agit jamais seul.

**Health et Cost** (DEC-0073, DEC-0079, DEC-0080). Production dit à quelle vitesse l'usine produit et où elle s'arrête. Health dit si elle travaille bien avec toi : les signaux, les regroupements de signaux de même cause (`CLU`), les améliorations proposées. Cost s'ouvre sur le budget du mois, puis la dépense par jour, par opération, par modèle, et chaque delivery contre son appétit. Une delivery qui dépasse son appétit te demande s'il faut continuer.

**L'optimizer** propose des diffs et ne les applique jamais (DEC-0088) : sur les instructions, les modèles, un check, une entrée du savoir, la liste de ce que la review ne signale pas. Chaque essai est déclaré avant de tourner et jugé sur des rejeux appariés de missions de l'usine elle-même, avec une part tenue à l'écart et une métrique de garde qui ne doit pas se dégrader. Tu gardes ou tu annules.

**Les rapports de friction** (DEC-0091). Un agent peut signaler sa friction à tout moment avec `minifactory report`, et chaque skill finit par un débrief de cinq champs. Tout ce qui peut pointer vers une amélioration atterrit dans une boîte unique. Un agent `inspection`, toutes les 50 missions ou à la demande, confronte les rapports aux événements, transforme ce qui tient en tickets et en améliorations, et écrit un rapport sur lequel tu décides.

## Réglages et portes humaines

Les **réglages** de l'usine sont partagés par tout le projet, gardés dans le store, et changés par l'humain seulement (DEC-0074) : le modèle et l'effort de chaque rôle, le flow (rondes, méthode de fusion, workflow qui fait porte, sessions en parallèle, fréquence du steward et de l'optimizer, budget), et une politique par porte : `human`, `veto <délai>` ou `auto`. `agent.toml` garde seulement comment lancer un agent sur cette machine.

Une politique ne change jamais qui est l'acteur d'une porte, seulement s'il doit agir. Trois portes restent `human` quels que soient les réglages : accepter une décision (donc un pari ou un plan), couper une release, accepter un risque.

Une porte est passée par l'humain, qu'il tape la commande ou qu'il la fasse lancer par un agent qu'il pilote : dans les deux cas l'acteur est `human`. Une session lancée pour un rôle porte un marqueur et le CLI lui refuse toute porte humaine (DEC-0010). Sur un projet servi, c'est le serveur qui l'impose : une session lancée par un runner ne tient qu'un jeton de job, qui ne passe jamais une porte, même si elle retire son marqueur (DEC-0100).

## Les agents

`minifactory agents list` liste chaque agent, et chacun a les mêmes verbes : `run`, `instructions`, `status`, `history` (DEC-0092).

- Agents de mission : `author`, `coder`, `reviewer`, `fixer`.
- Agents d'usine : `inspection`, `steward`, `product`, `bench`. L'optimizer est un rôle lancé toutes les N missions (DEC-0073).

Chaque rôle suit un skill versionné dans un jeu d'instructions (DEC-0011). Aucun agent ne décide : le steward, l'optimizer et l'inspection proposent, et leurs propositions finissent à une porte humaine.

## La vue

`minifactory view` est une coquille de pages (DEC-0060), dont la référence est le prototype `docs/prototypes/factory-shell.py` (DEC-0082).

| Section | Pages |
| --- | --- |
| (haut) | Home, Inbox |
| | Initiatives, Decisions, Tickets (une page par type) |
| Knowledge | Product, Architecture |
| Discovery | Shaping, Research, Sketches, Bench |
| Build | Deliveries, Missions, Checks, Releases |
| Factory | Production, Health, Cost, Sessions, Drives, Settings |
| (bas) | Preferences |

L'Inbox contient tout ce qui t'attend, dans un ordre fixe par type, et rien d'autre (DEC-0083). Chaque type d'enregistrement a ses onglets, chaque page ses vues enregistrées (DEC-0084), chaque enregistrement qui change d'état a un board en plus de sa liste (DEC-0081).

## Le serveur, la file et les runners

**Un déploiement, un projet** (DEC-0100). Un bouton « Deploy to Cloudflare » crée le Worker, le Durable Object et le bucket R2 du projet ; l'URL du Worker est l'identité du projet. En local, `minifactory project add <url>` ajoute ce serveur à un dépôt et `minifactory login <url>` garde ton jeton humain. Le serveur parle GraphQL, et expose aussi un endpoint MCP distant avec les mêmes opérations, pour lancer ou lire le travail depuis Claude : un transport de plus, sans règle propre.

**Trois jetons.** Un jeton humain passe les portes. Un jeton de runner prend et rend des jobs. Un jeton de job n'écrit que les entités de son job et ne passe jamais une porte.

**Le moteur de sync** (DEC-0101). Le serveur numérote chaque mutation acceptée d'un `syncId` unique ; chaque client garde un cache local, applique ses actions tout de suite avec le même modèle, les met en file, et reçoit les deltas des autres par WebSocket. Une action paraît instantanée ; un refus du serveur l'annule avec son message. Sans réseau, on lit le cache et les écritures attendent.

**La file et les runners** (DEC-0102). Le serveur crée les jobs depuis le flow (une session de coder, de review, de fix, ou un agent de l'usine) et les garde dans une file par projet. Un runner prend un job sous bail, renouvelé par un heartbeat ; un bail expiré rend le job à la file. Le serveur apparie un job à un runner selon ses besoins (outil, modèle, build), la priorité du projet et le budget, et fusionne la pull request d'un verdict valide aux checks verts par une GitHub App.

**Les machines** (DEC-0103). `machine.toml` dit une fois pour toutes quels projets une machine sert, avec une priorité chacun, et ses pools de runners : `local` (sur la machine, borné par ses cœurs), `cloud` (une session distante, comme Claude Code dans le cloud, bornée par le compte et le budget) ou `container`. Chaque pool a son outil, ses modèles et son nombre de places. Un seul processus, `minifactory runner start`, les fait tous tourner.

`minifactory overview` liste les projets par serveur et ouvre la vue de chacun (DEC-0030) ; la vue et l'overview se mettent à jour en direct.

## Ce qu'on retire, ce qu'on garde, ce qu'on perd

| Pièce | Décision | Raison |
| --- | --- | --- |
| Mission validée par un humain, avec checklist | Garde | seule porte avant le travail |
| Séparation des acteurs | Garde | personne ne juge son propre travail |
| Diff limité aux `touches` de la mission | Garde | devenu un job des checks (`check mission`) |
| Tests de chaque jalon commités avant son code | Garde | vérifié par `check mission` depuis `git log` |
| Portes humaines | Garde | réglées par politique, trois restent humaines |
| Lanes `light` et `full` | Retire | les checks exécutent, la review lit une checklist fixe (DEC-0085) |
| Reviewer qui lance les checks | Retire | GitHub Actions les lance sur la pull request (DEC-0064) |
| Fusion locale par l'orchestrateur | Retire | la fusion est celle de la pull request, par squash |
| État dans des refs git, GitHub comme autorité | Remplace | un serveur par projet sur Cloudflare (DEC-0100) |
| Orchestrateur au premier plan sur ta machine | Remplace | file sur le serveur, runners sur n'importe quelle machine (DEC-0102, DEC-0103) |
| Carnet et notes typées | Retire | tickets, pièges de l'Architecture, Research, fichiers de drive (DEC-0067) |
| Attaques en projet jetable, recherche de contournement | Retire | un contournement visible dans le diff est un finding comme un autre |
| Une session de review unique | Remplace | pipeline de finders et de vérificateurs (DEC-0086) |
| Initiative au sens de DEC-0048 | Renomme | devient delivery ; initiative désigne la stratégie |

**La dépendance à GitHub.** Les checks tournent sur GitHub Actions et la fusion passe par l'API GitHub. Un dépôt privé paie ses runners ou fournit les siens.

**La dépendance à Cloudflare.** L'état vit dans un Durable Object, produit propriétaire. Le coût est faible (environ 5 dollars par mois, une dizaine pour 10 humains et 40 agents), et l'export en bundle git et JSONL borne le coût d'un départ.

## Risques et limites

- **Défauts que seule l'exécution montre.** Le reviewer ne lance rien : un défaut qu'aucun check ne couvre passe. La réponse est un check.
- **Vérificateur qui se trompe dans les deux sens.** Un défaut confirmé est prouvé par un test que les checks lancent, pas par la parole du vérificateur.
- **Coût de la review.** Deux à quatre runs de finders plus un vérificateur par finding : environ sept appels pour une mission moyenne.
- **Savoir périmé.** Atténué par les citations du code, vérifiées dans les checks, à la review et à l'injection.
- **Signaux classés trompeurs.** Leur précision est mesurée, et un comportement qui ne prédit aucun résultat dur sur 100 missions est proposé au retrait.
- **Optimizer qui triche avec sa mesure.** Rejeux appariés, part tenue à l'écart, métrique de garde, et revue humaine pour toute surface manipulable.
- **Un seul écrivain par projet.** Un Durable Object traite une requête à la fois, avec une limite douce d'environ 1 000 par seconde ; une équipe de 40 agents en demande 10 à 20 en pointe. Au-delà, on découpe par mission.
- **Hors ligne.** Le travail continue sur le cache, mais un runner ne prend pas de job sans le serveur, et une porte mise en file est refusée si son entité a bougé entre-temps.

## Tranché et encore ouvert

**Tranché.**

- La hiérarchie Initiative > Pitch > Delivery > Mission > Ticket (DEC-0063).
- Une mission, une pull request, des checks GitHub Actions qui font porte avant la review (DEC-0064).
- Pas de lane. La review lit, les checks exécutent (DEC-0085), en pipeline de finders et de vérificateurs (DEC-0086).
- Le travail à faire est un ticket, les questions aussi ; les notes sont retirées (DEC-0065 à DEC-0067).
- Une décision dit ce qu'on gagne et risque, porte un delta, et seule elle autorise un pari ou un plan (DEC-0068).
- Le Product, l'Architecture et la Research sont des états courants dans le store, qui citent le code (DEC-0069 à DEC-0071, DEC-0089).
- Les rondes de fix sont limitées à 3, puis la mission t'attend dans l'Inbox (DEC-0021).
- Il n'y a qu'un acteur humain, et trois portes restent toujours humaines (DEC-0010, DEC-0074).
- Un seul entrepôt local d'événements bruts nourrit toute mesure (DEC-0090).
- `factory-shell.py` est la référence de la vue (DEC-0082).
- Tous les champs, rôles et commandes sont en anglais.
- Ce dépôt ne fait pas de dogfooding : décisions et missions sont des fichiers dans `work/`.
- L'état de l'usine vit sur un serveur Cloudflare par projet, le code sur GitHub ; un moteur de sync façon Linear ; une file par projet et des runners déclarés par machine (DEC-0100 à DEC-0103).

**Encore ouvert.**

- [ ] Ce dépôt adopte-t-il le gabarit de décision de DEC-0068 (gain, risque, taille, delta) ? Une décision ultérieure le dira.
- [ ] DuckDB embarqué ou binaire externe pour l'entrepôt : à trancher après mesure du coût d'un build `duckdb` embarqué (DEC-0090).
- [ ] Comment partager les agrégats entre plusieurs machines, chacune ayant son propre entrepôt (DEC-0090).
- [ ] Un déploiement peut-il plus tard porter plusieurs projets, un Durable Object chacun (DEC-0100) ?
- [ ] Une session Claude Code dans le cloud peut-elle être lancée et suivie par un programme de façon fiable ? Le spike de MIS-0153 le dira.
- [ ] Quand les projets en refs git cessent d'être acceptés, une fois les projets existants importés (MIS-0148).
- [ ] Le prochain jeu d'instructions : skills `review-contract`, `review-defects` et `verify-finding`, `review-mission` réduit à la synthèse, et plus de règle de lane dans `write-mission` (DEC-0085, DEC-0086).
