# Minifactory : nouvelle direction

Document de direction, en français. Les décisions de `work/decisions/` en sont tirées. Quand il contredit une décision acceptée, la décision l'emporte.

## Résumé

Minifactory devient plus léger : une mission validée par un humain, un implémenteur (`coder`) qui avance jalon par jalon sous le contrôle du CLI, un reviewer indépendant, des rondes de correction (`fixer`), et des dossiers de travail ("drives") sauvegardés dans des refs git. On retire le gel des tests par hash, le routage de modèle par score, les tiers, le rejeu des checks et la plupart des détecteurs de triche. L'auteur choisit le modèle de la mission, par un simple mapping de configuration.

La direction tient en six idées :

1. **Un seul flow simple** : l'auteur écrit la mission, tu la valides, l'implémenteur la réalise par jalons, le reviewer la juge, le fixeur corrige ce que le reviewer relève.
2. **Le CLI structure le travail** : l'agent doit déclarer le jalon qu'il commence, la phase (tests puis implémentation) et sa fin. Tu vois en permanence où il en est.
3. **Les drives** : une entité permissive. Chaque mission a un drive structuré par le CLI (jalons, corrections, findings), et une mission peut en créer d'autres, partagés et permanents. Ce sont de vrais dossiers, lisibles avec `ls`, `cat` et `grep`, sauvegardés automatiquement dans une ref git. Un crash n'efface rien.
4. **Un carnet global du repo** : un drive partagé et permanent où les reviewers écrivent les findings retenus, que les autres agents lisent en lecture seule.
5. **Gouvernance et état dans les refs** : décisions, missions (brouillons compris), questions et conversations n'existent plus dans le code. Tout passe par les refs, comme avec un service externe de type Linear. Seuls les tests et checks qui s'exécutent contre le code restent dans l'arbre, et les missions sont matérialisées dans les environnements de travail.
6. **Pilotage depuis Claude** : un MCP permet de lire l'inbox et d'accepter une décision en ton nom, avec une confirmation humaine qui ne peut pas être contournée par l'agent.

La garantie qu'on affaiblit est l'indépendance des tests : ils ne sont plus figés avant le travail. Le reviewer devient le seul contrôle indépendant.

## Point de départ

Le premier Minifactory (`minifactory-legacy`) protège contre la triche des agents grâce à des tests écrits avant le travail et figés par hash, ce qui coûte beaucoup de mécanique. Il a déjà retiré les holdouts, la signature et le rôle de scorer, mais le poids restant sert surtout à deviner si l'agent a triché. La mini-usine est un développement supervisé sur une machine, où un humain regarde le travail en direct : une partie de ces garde-fous fait double emploi avec cette supervision. Le gel par hash demande aussi qu'un auteur écrive tous les tests avant le moindre code, ce qui devient un bourbier sur les missions larges.

## Le nouveau flow

Une mission, validée par un humain, traverse quatre rôles successifs. Tous les noms sont en anglais : `author`, `coder`, `reviewer`, `fixer`.

1. **Auteur.** Il écrit la mission en texte : l'objectif, les jalons, une checklist de ce qui doit être vrai à la fin, et les champs classiques, dont la difficulté et le modèle (une configuration associe chaque niveau à Sonnet ou Opus). Tu la valides. C'est la seule porte avant le travail.
2. **Implémenteur (`coder`).** Il traite les jalons dans l'ordre. Pour chaque jalon, il écrit d'abord les tests, puis le code, et peut lancer ses tests. Les tests sont commités avant le code, étape que le CLI enregistre.
3. **Reviewer.** Un agent frais, qui lance lui-même les checks sur le code final, lit le diff, les carnets de l'implémenteur et passe la checklist. Verdict : valide ou non, avec une liste de retours.
4. **Fixeur (`fixer`).** Si le verdict est non, il traite les retours un par un avec le même suivi que les jalons.
5. **Fin.** Le cycle s'arrête après 3 rondes de fix. Si le reviewer refuse encore, la mission passe dans un état "problème" enregistré dans le log, et tu décides de la suite.

Les missions restent larges : une mission couvre plusieurs jalons. Les tests sont écrits jalon par jalon, au moment de l'implémenter.

## Suivi structuré par le CLI

C'est le CLI qui enregistre où en est l'agent, pas l'agent qui le raconte. Il refuse les étapes dans le désordre.

| Étape déclarée | Ce que le CLI enregistre | Ce qu'il refuse |
| --- | --- | --- |
| Début d'un jalon | le jalon en cours | un deuxième jalon ouvert en même temps |
| Tests écrits | le hash des fichiers de test | passer à l'implémentation sans cette étape |
| Implémentation terminée | le hash de l'arbre | clôturer sans avoir écrit les tests |
| Jalon terminé | un événement daté | commencer le jalon suivant avant cette clôture |
| Début et fin d'un retour de review | le retour traité | clôturer la ronde avec un retour non traité |

Le hash des tests enregistré avant le code permet au reviewer de voir si un test a été modifié après coup pour faire passer le code.

## Les drives

Un drive est une entité : un vrai dossier dans l'espace de travail, sauvegardé dans une ref git. L'agent y lit et écrit avec `ls`, `cat` et `grep`, sans connaître le CLI. Une ref git pointe vers un commit dont l'arbre est le dossier : pousser, c'est committer le dossier ; récupérer, c'est le déposer.

Le système est permissif : un drive peut être lié à une mission ou partagé entre plusieurs, éphémère ou permanent.

| Champ | Valeurs | Sens |
| --- | --- | --- |
| `id`, `name` | texte | comment missions et agents le désignent |
| `scope` | `mission` ou `shared` | lié à une mission, ou utilisable par plusieurs |
| `lifetime` | `mission` ou `permanent` | nettoyé après la mission, ou conservé |
| `layout` | `imposed` ou `free` | le CLI crée la structure, ou les auteurs choisissent |
| `writers` | liste de rôles | qui peut écrire ; aucun par défaut |
| `readers` | liste de rôles | qui peut lire ; tous par défaut |

**Le drive de mission.** Chaque mission en reçoit un automatiquement, à structure imposée : un dossier par jalon, un par ronde de correction, plus un dossier de findings. Il n'y a qu'un écrivain à la fois (le coder, puis le fixer).

```
drive/MIS-0016/
  milestones/
    J1/        notes.md, essais.md
    J2/
  fixes/
    round-1/   item-3.md
  findings/    propositions de l'agent, jugées par le reviewer
```

Une session qui reprend après un crash, un fixer ou le reviewer lit directement les dossiers des jalons précédents avec `ls milestones/` ou `grep -r`, sans rien charger d'autre.

**Les autres drives.** Une mission peut en déclarer d'autres dans son `mission.md` : en créer un nouveau, partagé et permanent ou non, ou utiliser un drive existant en lecture ou en écriture, dans les limites de ses `writers`. Un humain valide la mission, donc valide chaque drive qu'elle crée ou qu'elle ouvre à un rôle.

**Accès.** Lecture seule pour les rôles qui n'ont pas le droit d'écrire, par montage en lecture seule et par contrôle du CLI. Un drive a un écrivain à la fois, donc rien à fusionner. Un drive partagé que plusieurs missions peuvent écrire l'est par un fichier par entrée sous des noms uniques, ou sous un bail pris par le CLI.

**Quand ça se synchronise.**

- Aux frontières connues du CLI : début de jalon (le CLI crée son dossier), fin de jalon ou de fix (pousser), reprise après crash (récupérer).
- En continu, par un daemon `minifactory drive watch` qui regroupe les écritures (quelques secondes sans nouvelle écriture, puis un seul commit et un seul push), à la manière de Notion.
- Avec des signaux explicites de l'agent : il déclare qu'il commence à modifier un ensemble de fichiers, puis que c'est terminé. Un seul lot cohérent est poussé à la fin.
- Un hook sur les écritures de l'agent reste possible en complément. Le choix se fait par un petit spike.

**Visibilité.** Chaque début et chaque fin d'édition, chaque fichier touché et chaque jalon en cours apparaissent dans les logs, même sur ta propre machine.

Une écriture de drive n'est pas un changement d'état : elle fonctionne comme un commentaire, possible hors ligne, rattrapée au prochain `sync`, et un push qui échoue ne bloque jamais l'agent. Texte seulement, taille plafonnée par drive, aucun secret. Une commande du CLI nettoie un drive selon sa durée de vie.

## Le carnet global du repo

Le carnet est un drive comme un autre, sans mécanisme particulier : `notebook`, portée `shared`, durée `permanent`, un fichier par finding, écrit par les `reviewer`, lu par tous. Rien n'empêche d'autres drives permanents partagés, par exemple un drive de références que plusieurs missions lisent.

**D'où viennent les findings.** Le coder et le fixer notent leurs trouvailles dans `findings/` du drive de leur mission, comme propositions. Le reviewer tranche : il les intègre au carnet (reformulées si besoin, avec statut et lien vers un commit) ou les écarte.

- On n'efface jamais, on ajoute.
- Chaque finding pointe vers un fichier et un commit, et porte un statut : ouvert, corrigé, obsolète. Le fixer note "je pense l'avoir corrigé", le reviewer ferme à la review suivante.
- Le brief d'une mission n'inclut que les findings liés à ses fichiers.
- Une observation n'est pas une règle : si elle doit durer, elle est promue en décision que tu acceptes.

## Contenu dans l'arbre ou dans les refs

Le critère : est-ce que ça doit suivre le code, ou être identique partout maintenant ?

| Famille | Exemples | Où | Pourquoi |
| --- | --- | --- | --- |
| Exécuté contre le code | checks, tests, skills, règles, architecture | arbre git | doit être à la bonne version quand on checkout un vieux commit |
| Gouvernance | décisions, initiatives, missions (brouillons compris) | refs | l'acceptation humaine est la review ; plus de PR pour pousser un texte |
| État et conversation | claims, questions, réponses, commentaires, findings, drives | refs | doit être identique partout, tout de suite |
| Généré | `AGENTS.md` | arbre git | digest de ce qui est accepté, jamais édité à la main |

**Une ref par entité.** Tout ce qui a sa propre page, son propre état et son propre fil de discussion a sa propre ref, sous un identifiant global : `missions/MIS-0001`, `milestones/MIL-0001`, `fixes/FIX-0001`, `decisions/DEC-0001`, `drives/DRV-0001`. Le lien jalon vers mission est un champ, pas un nom, ce qui évite le conflit fichier et dossier de git. Le dernier commit de chaque ref porte un instantané de l'état, pour qu'un dashboard liste les jalons du dépôt et ouvre l'un d'eux sans rejouer l'historique. Les numéros viennent d'une ref compteur par type, avancée par compare-and-swap (DEC-0009).

Les missions et les décisions n'existent plus dans le code : elles sont créées, relues et acceptées directement dans les refs, sans état intermédiaire entre brouillon et prêt. Le contenu est matérialisé en dossier uniquement dans les environnements de travail.

**Ce qu'on perd.** GitHub n'affiche pas ces refs : pas de diff, de blame ni de recherche, donc le CLI doit être excellent (`show`, `log`, `search`, `diff`). Un clone neuf n'a rien tant que le refspec n'est pas posé, et la CI doit aussi le récupérer. GitHub ne peut pas protéger ces refs contre un force-push : on détecte, on ne prévient pas. C'est acceptable pour une personne ou une petite équipe de confiance.

Ce dépôt-ci ne fonctionne pas sur ce système (pas de dogfooding) : ses décisions et missions sont des fichiers dans `work/`.

## Gouverner depuis Claude et superviser plusieurs repos

Tout l'état étant dans des refs git standard, un outil externe peut le lire sans serveur dédié.

**Supervision multi-repos, en lecture.** Une application garde une liste de repos, récupère `refs/minifactory/*` (par `git fetch` ou par l'API GitHub `matching-refs`), puis rejoue les logs. Elle réutilise la crate `minifactory-model` (sans I/O) ou appelle `minifactory inbox --json`, plutôt que réimplémenter les règles. Un webhook GitHub sur les `push` évite le polling. Les repos en mode `solo` ne poussent rien et restent invisibles.

**Les portes humaines.** Une porte (`accept`, `answer`, `approve`, `ready`) est passée par l'humain, qu'il tape la commande lui-même ou qu'il demande à l'agent qu'il pilote de la lancer : dans les deux cas l'acteur du log est `human`. Une seule règle reste : une session d'agent lancée par l'orchestrateur pour un rôle (`author`, `coder`, `reviewer`, `fixer`) porte un marqueur de rôle et le CLI lui refuse toute porte humaine, pour qu'un coder ne puisse pas valider son propre travail. Le log distingue donc `human` et `agent:<role>`, rien d'autre (DEC-0010).

La garantie est plus faible qu'une confirmation sur un vrai terminal : un agent qui retire son marqueur ou qui écrit les refs avec `git` peut passer une porte. On le détecte après coup, on ne l'empêche pas, ce qui est acceptable pour une personne ou une petite équipe de confiance.

Un serveur MCP, si on en fait un un jour, n'est qu'un transport de plus pour les mêmes commandes, sans confirmation propre.

Ordre conseillé : application de supervision en lecture seule d'abord.

## Ce qu'on retire, ce qu'on garde, ce qu'on perd

| Pièce | Décision | Raison |
| --- | --- | --- |
| Mission validée par un humain, avec checklist | Garde | seule porte avant le travail |
| Séparation des acteurs | Garde | personne ne juge son propre travail |
| Diff limité aux fichiers autorisés de la mission | Garde | contrôle mécanique trivial et utile |
| Portes humaines | Garde | c'est la gouvernance |
| Rejeu des checks sur l'arbre final en worktree propre | Retire | trop lourd à maintenir ; le reviewer lance les checks lui-même |
| Gel des tests par hash avant le travail | Retire | remplacé par le hash des tests enregistré à l'étape "tests écrits" |
| Grille de score et routage par classe de modèle | Retire | l'auteur renseigne la difficulté et le modèle, une configuration les associe |
| Tiers T0, T1, T2 | Retire | deux modes suffisent : avec ou sans reviewer |
| Détecteurs de triche (hors périmètre du diff) | Retire | le reviewer lit le diff et les carnets |
| Runs reprenables, budgets de tentatives, calibration | Retire | la reprise passe par les drives |
| Fixer | Agent nommé à part | même mécanisme que l'implémenteur avec une liste de retours |

**La garantie perdue.** Les tests ne sont plus écrits indépendamment avant le travail : l'implémenteur peut en écrire de complaisants ou en affaiblir un. METR a mesuré ce comportement dans 30,4 % des runs d'un benchmark pour un modèle. Compensations peu coûteuses : la checklist vient de l'auteur et tu la valides ; le hash des tests est enregistré avant le code ; le reviewer est un agent frais qui lance lui-même les checks.

## Risques et limites

- **Reviewer complaisant ou aveugle.** Il doit être frais, lire les carnets et le diff, lancer lui-même les checks et suivre la checklist. Tu restes la dernière porte.
- **Tests complaisants écrits par l'implémenteur.** Compensé par le hash enregistré avant le code et par la checklist de l'auteur.
- **Refs invisibles dans GitHub.** Le CLI doit proposer `show`, `log`, `search` et `diff` de bonne qualité dès le départ.
- **Pas de protection réelle des refs.** Les gardes tournent côté client ; on détecte après coup.
- **Taille et secrets des drives.** Texte court, taille plafonnée, rien de secret.
- **Findings périmés.** Sans statut ni lien vers un commit, le carnet se remplit de remarques fausses.
- **Portes humaines contournables.** Un agent de rôle qui retire son marqueur ou écrit les refs avec `git` passe une porte. Détection après coup seulement (DEC-0010).

## Tranché et encore ouvert

**Tranché.**

- Le rejeu des checks en worktree propre est abandonné : trop lourd, délégué au reviewer.
- Les rondes de fix sont limitées à 3, puis la mission passe dans un état "problème".
- Il n'y a qu'un acteur humain : agir par le CLI ou par un agent qu'il pilote revient au même (DEC-0010). Seules les sessions d'agents de rôle se voient refuser les portes humaines.
- Les missions en brouillon vont directement dans les refs, sans état intermédiaire.
- Tous les champs, rôles et commandes sont en anglais : `author`, `coder`, `reviewer`, `fixer`.
- Le reviewer d'une autre famille de modèle est abandonné.
- Le routage par difficulté vers un modèle est abandonné : l'auteur écrit la difficulté et le modèle.
- Chaque entité a sa propre ref sous un identifiant global (DEC-0009).
- Le carnet global est un drive partagé et permanent, et le système de drives est une entité permissive : portée, durée de vie, structure et droits d'accès par rôle.
- Ce dépôt ne fait pas de dogfooding : décisions et missions sont des fichiers dans `work/`.

**Encore ouvert.**

- [ ] Spike de synchronisation : daemon `drive watch` avec signaux de début et de fin d'édition, hook seul, ou les deux ?
- [ ] Quelle taille maximale par drive, comment séquencer deux missions qui écrivent un même drive partagé, et qui nettoie quand une mission est annulée ?
- [ ] Comment les missions sont-elles matérialisées dans un environnement de travail, et qui les met à jour ?
