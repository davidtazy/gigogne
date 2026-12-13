# Gigogne : instructions pour tout agent

Gigogne aide un développeur à suivre ce que produit un agent **sans lire le code**.
L'agent déclare, code et corrige. Gigogne extrait, compare et affiche. Le développeur décide.

Ce fichier est la seule source d'instructions, quel que soit l'agent ou le LLM.
Gigogne est son propre projet pilote : les règles ci-dessous s'appliquent à ce dépôt.

## Quoi lire, et quand

Ne charge que ce que l'étape demande.

| Étape | Lire |
|---|---|
| Toujours | `docs/vocabulaire.md` |
| Découper un besoin, toucher à la carte | `docs/connaissances/decoupage.md` |
| Écrire ou modifier un scénario | `docs/connaissances/atdd.md` |
| Écrire un test, choisir une couche | `docs/connaissances/strategie-de-test.md` |
| Modifier la CLI ou un format de fichier | `docs/connaissances/independance-agent.md` |
| Comprendre un choix passé, les étapes | `docs/decisions.md`, `docs/plan.md` |

Les skills de `.agents/skills/` sont des procédures détaillées. Ouvre le `SKILL.md` si ton
outil ne les charge pas seul. **En cas de conflit, les documents de `docs/` l'emportent.**

## La boucle d'une évolution

1. **Cadrer** : proposer la séquence et les scénarios. S'arrêter tant que le développeur n'a pas validé.
2. **Déclarer** : écrire l'intention. Elle est figée avant de coder ; tout ajout ultérieur est signalé comme tel.
3. **Coder** : un scénario à la fois. Le test échoue d'abord, pour la bonne raison, puis le code le fait passer.
4. **Contrôler** : comparer l'intention au constat. Corriger chaque écart, ou le justifier en une phrase.
5. **Publier** : mettre à jour la page, puis soumettre la merge request. Le développeur merge.

Tant que Gigogne ne sait pas faire une étape, fais-la à la main dans le format prévu,
marque-la « fait à la main » et ajoute le manque à `docs/manques.md`.

## Commandes

- `cargo build --release`, puis `install -D -m 755 target/release/gigogne ~/.local/bin/gigogne` :
  installe la commande `gigogne`, pour s'en servir dans un autre projet
- `gigogne init`, dans cet autre projet : y installe le guide pour son agent (`src/guidance/guide.md`) et trois skills de `.agents/`
- `cargo run -q -- map` : domaines, composants, flux déclarés, et ce que la carte oublie
- `cargo run -q -- check` : ce qui, dans la carte et les scénarios, ne suit plus le code ; échoue s'il faut corriger
- `cargo run -q -- diff main` : écarts avec l'intention, composants, chemins de la carte et flux changés depuis `main`, travail commité seulement
- `cargo run -q -- scenarios main` : scénarios ajoutés, modifiés ou supprimés depuis `main` ;
  avec `--tests rapport.xml` (JUnit), dit aussi s'ils réussissent
- `cargo run -q -- build main` : écrit la page de la branche dans `.gigogne/page.html` ;
  avec `--tests rapport.xml`, elle affiche les résultats
- `cargo run -q -- build main --plan` : la même page, avant de coder : objectif, composants annoncés et budget mental
- `cargo test` : toutes les couches
- Pour une page qui montre tous les résultats, après le dernier commit :
  1. `JUNIT_DIR=target/junit cargo test --no-fail-fast`
  2. dans `web/` : `npm test -- --reporter=junit --outputFile=../target/junit/web.xml`
  3. `cargo run -q -- build main $(printf -- '--tests %s ' target/junit/*.xml)`
- Dans `web/`, avec Node 22 ou plus : `npm ci --ignore-scripts`, puis `npm test`, `npm run check` et `npm run dev`
- Après un changement de la page : `npm run build`, qui met à jour `src/rendering/page.html`
- `cargo fmt --check` et `cargo clippy --all-targets -- -D warnings` : avant chaque commit

## Interdits

- Verrouiller un scénario, ou modifier un scénario verrouillé sans le demander.
- Réécrire l'intention pour la faire correspondre au résultat.
- Supprimer, désactiver ou affaiblir un test pour obtenir du vert.
- Présenter une affirmation comme une preuve : une preuve vient d'un outil.
- Dépasser le budget mental sans proposer de redécoupage.
- Pousser, merger ou créer un dépôt distant sans accord du développeur.

## Langue

Français pour les échanges, la documentation et les scénarios. Anglais pour les noms dans le
code et les fichiers, selon la colonne « Nom code » du vocabulaire.
