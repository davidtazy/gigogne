# Plan

## Étapes

| Étape | Contenu | Validée si |
|---|---|---|
| 0. Prototype | Carte, constat, page, intention et écarts, affichage du budget | La page aide à comprendre une évolution plus vite que le diff Git |
| 1. MVP | Scénarios et résultats de tests, lien dans la merge request | Une vraie merge request est mergée sans ouvrir le code |
| 2. Découpage | Négociation, redécoupage vérifié, calibration | Une grosse demande devient plusieurs évolutions indépendantes |
| 3. Poupées russes | Tests par zoom, forme pyramide ou diamant, tests sans scénario en échec ou modifiés | Un déséquilibre est détecté |
| 4. Données et confiance | Constat de schéma, scénarios verrouillés, mutation testing | Une migration risquée et un test creux sont repérés |
| 5. Extension | Autres langages, contract testing | Selon l'usage |

Avant de conclure l'étape 0, essayer Gigogne sur un projet existant et sur un simple script.

## Domaines de Gigogne

| Domaine | Responsabilité |
|---|---|
| Cadrage (`framing`) | Intention, scénarios, budget mental |
| Extraction (`extraction`) | Carte et instantanés |
| Comparaison (`comparison`) | Constat, écarts, alertes |
| Restitution (`rendering`) | Page et zoom |
| Accompagnement (`guidance`) | Guide pour les agents des projets |

## Séquence de l'étape 0

| # | Évolution | Vérifiable par le développeur |
|---|---|---|
| 1 | Lire la carte, ranger les fichiers par domaine | `gigogne map` affiche les domaines de Gigogne |
| 2a | Prendre l'instantané d'un commit | Les scénarios, pas encore de commande |
| 2b | Comparer deux commits | `gigogne diff` : composants ajoutés, modifiés, supprimés |
| 2c | Nommer les composants retirés de la carte | `gigogne diff` les montre comme supprimés, au lieu de « Non rangé » |
| 3a | Produire les données de la page | `gigogne diff --json` |
| 3b | Afficher la page à partir d'un exemple | Boîtes colorées et zoom |
| 3c | Réunir les deux dans un seul fichier HTML | Les scénarios, pas encore de commande |
| 3d | Écrire la page depuis la ligne de commande (RENDERING-11 et 12) | `gigogne build` |
| S1 | Voir les scénarios changés | `gigogne scenarios main` |
| S2a | Voir l'avant et l'après d'un scénario modifié | `gigogne scenarios main` |
| S2b | Mettre les scénarios dans les données de la page | Les scénarios, rien de visible |
| S2c | Les lire en entier sur la page | Étant donné, Quand, Alors dans la page |
| S3a | Dire si les scénarios réussissent, d'après l'outil de test | `gigogne scenarios main --tests rapport.xml` |
| S3b | Mettre les résultats dans les données de la page | Les scénarios, rien de visible |
| S3c | Les afficher sur la page | Réussi, échoué, non testé ou à relancer |
| V1 | Voir les domaines, leur responsabilité et leurs flux | Un schéma en haut de l'architecture |
| V2 | Signaler un flux ajouté, modifié ou supprimé | « Nouveau flux : Cadrage → Comparaison » |
| J | Faire produire un rapport JUnit aux tests Rust de Gigogne | Gigogne affiche ses propres résultats |
| A | Alerter quand un composant change sans qu'aucun scénario ne change | « Facture a été modifié, mais aucun scénario n'a changé » |
| I | Installer les consignes pour les agents d'un autre projet | `gigogne init` |
| D1 | Signaler ce qui ne correspond plus au code | `gigogne check` |
| D3 | Dire à l'agent comment faire évoluer l'architecture, avant D2 : sans cela, il ne lance pas `gigogne check` | Une section du guide |
| D4a | Montrer dans le terminal les chemins changés dans la carte | `gigogne diff` |
| D4b | Mettre les chemins changés dans les données de la page | Les chemins, rien de visible |
| D4c | Les montrer sur la page | Un composant dont les chemins ont changé |
| D4d | Demander à l'agent de résumer tout changement de la carte | Une consigne du guide |
| D2 | Montrer les domaines qui changent toujours ensemble | À définir |
| 4a | Lire l'intention, calculer les écarts | `gigogne diff` : changements non annoncés |
| 4b1 | Mettre l'intention et le budget mental dans les données de la page | Rien de visible |
| 4b2 | Présenter l'évolution sur la page avant de coder : objectif, composants annoncés, budget mental | « 5 composants sur 3 », avant le code |
| 4c1 | Mettre les écarts dans les données de la page | Rien de visible |
| 4c2 | Montrer les écarts en haut de la page | Non annoncé, ou annoncé mais absent |
| 4d | Demander aux agents d'écrire l'intention et de présenter la page avant de coder | Une consigne du guide |
| 4e1 | Mettre le nom de la branche dans les données de la page | Rien de visible |
| 4e2 | Afficher le nom de la branche, au lieu de `HEAD` | « Branche feat/x, comparée à main » |
| 4f | Demander à l'agent d'envoyer la page elle-même, et de ne pas deviner le découpage | Deux consignes du guide |
| 4g | Garder le schéma sur un téléphone, réduit puis agrandissable | Le schéma, au lieu d'une liste de cadres |
| 4h | Montrer que les comportements existants marchent toujours | « Non-régression : 12 comportements existants sur 12 réussis » |
| 4i | Relier les scénarios aux composants, et montrer ce qui protège un composant modifié | « Modifié sans protection » |
| 4j | Demander aux agents de relier les scénarios aux composants | Une consigne du guide |
| 4k | Proposer un refactor à part quand il rend l'évolution plus petite | Une consigne du guide |
| J1 | Refactor : lancer les tests d'acceptation Rust depuis le Socle | Rien de visible |
| J2 | Écrire leur rapport JUnit, dans le Socle | Tous les scénarios de Gigogne ont un résultat sur la page |
| G1 | Écrire le guide en anglais | Rien d'autre ne change |
| G2 | Installer des skills dans `.gigogne/skills`, depuis le binaire, et dire à l'agent quand les ouvrir | `gigogne init` |
| G3 | Ranger les fonctions d'un script dans les composants, selon la carte | « `facture.py#total` modifié », et `gigogne check` signale une fonction non rangée |
| G4 | Aider le développeur à choisir entre ranger des fichiers et ranger des fonctions | Une consigne du guide |
| G6 | Lire les fonctions dans 15 langages, au lieu de six | Java, PHP, Ruby, C, C++… |
| T1 | Décrire les travaux de l'agent, prévus puis faits | « Ce que l'agent va faire », puis « Ce que l'agent dit avoir fait » |
| U1 | Démarrer en demandant une évolution : l'agent s'occupe de la carte | Le message de `gigogne init`, une consigne du guide, le README |
| U2 | Ouvrir le diff d'un fichier, et voir combien de lignes ont changé | « total.rs +2 −1 », puis ses lignes au clic |
| G5 | Compter les fonctions à part des fichiers | « 2 fonctions », au lieu de « 2 fichiers » |

## Mesures

Temps de revue, part des évolutions acceptées sans lire le code, défauts découverts après
acceptation, tokens par évolution, part des évolutions jugées trop grosses à la revue.
