# Vocabulaire

Un concept = un seul mot, dans les échanges, l'interface et le code.

## Le travail

| Terme | Nom code | Définition |
|---|---|---|
| Besoin | `need` | Demande de départ, en langage métier. Donne une ou plusieurs évolutions. |
| Évolution | `change` | Plus petit changement livrable seul : un domaine, une merge request. |
| Séquence | `sequence` | Liste ordonnée des évolutions qui répondent à un besoin. |
| Budget mental | `budget` | Taille maximale d'une évolution pour rester compréhensible par l'humain. Sans rapport avec les tokens. |
| Axe de découpage | `split_axis` | Critère utilisé pour répartir une évolution trop grosse. |
| Calibration | `calibration` | Ajustement du budget mental, à la baisse ou à la hausse. L'agent propose, le développeur décide. |
| Langage commun | `vocabulary` | Mots du métier partagés par le développeur et l'agent, dans `.gigogne/vocabulary.md`. Équivaut à l'ubiquitous language du DDD. |
| Guide | `guide` | Fichier `.gigogne/guide.md` : dit à l'agent d'un projet comment travailler avec Gigogne. |

## Le découpage

| Terme | Nom code | Définition |
|---|---|---|
| Domaine | `domain` | Partie du métier avec ses règles et ses mots. Équivaut au bounded context du DDD. |
| Système | `system` | Zoom 1 : l'ensemble du logiciel, vu de l'extérieur. |
| Conteneur | `container` | Zoom 2 : ce qui s'exécute ou stocke séparément. Pas forcément Docker. |
| Composant | `component` | Zoom 3 : groupe de code ayant une responsabilité. Appartient à un seul domaine. |
| Code | `code` | Zoom 4 : fichiers, fonctions, classes. |
| Socle | `shared` | Domaine spécial pour le code partagé. À garder petit. |
| Responsabilité | `responsibility` | Ce que fait un domaine, en une phrase sans « et ». Déclarée dans la carte. |
| Flux | `flow` | Données qu'un domaine envoie à un autre. Déclaré dans la carte, pas vérifié dans le code. |
| Contrat | `contract` | Accord sur les échanges entre deux domaines ou conteneurs. |
| Carte | `map` | Fichier `domains.yml`, validé par le développeur, qui relie dossiers, domaines et composants. Pour un petit projet, elle peut ranger chaque fonction : `facture.py#total`. |

## La comparaison

| Terme | Nom code | Définition |
|---|---|---|
| Intention | `intent` | Ce que l'agent déclare vouloir changer. |
| Description des travaux | `summary` | Ce que l'agent dit avoir fait, et ne pas avoir fait. Une affirmation, jamais une preuve. Séparée de l'intention, qui reste figée. |
| Instantané | `snapshot` | État du projet extrait par les outils à un commit donné. |
| Constat | `delta` | Différence entre deux instantanés : ajouté, modifié, supprimé. |
| Écart | `gap` | Différence entre intention et constat : non annoncé, ou annoncé mais absent. |
| Dérive | `drift` | La carte, le langage commun ou les scénarios ne correspondent plus au code. |
| Alerte | `alert` | Point qui demande l'attention du développeur. |

## Les tests

| Terme | Nom code | Définition |
|---|---|---|
| Règle | `rule` | Ce que le métier impose. |
| Scénario | `scenario` | Exemple concret d'une règle, en Étant donné / Quand / Alors. Validé par le développeur. |
| Valeur nommée | `named_value` | Valeur d'un scénario, écrite avec le nom de sa variable dans le code : `[too_much_import_watts = 1000 W]`. |
| Test | `test` | Code exécutable qui vérifie un scénario ou un détail technique. |
| Couche | `layer` | Type de test : E2E, contrat, intégration, acceptation, unitaire. |
| Forme | `shape` | Répartition visée entre les couches : pyramide ou diamant. |
| Verrouillé | `locked` | Scénario validé par l'humain : toute modification crée une alerte. |
| Preuve | `evidence` | Résultat produit par un outil, jamais une affirmation de l'agent. |

## La revue

| Terme | Nom code | Définition |
|---|---|---|
| Page | `page` | Site statique généré pour une évolution et lié à sa merge request. |
| Vue | `view` | Section de la page : architecture, données ou tests. |
| Zoom | `zoom` | Niveau de détail de 1 à 4, commun à l'architecture et aux tests. |
| Zone sensible | `sensitive` | Code dont la lecture humaine reste recommandée. |

## Mots à éviter

| À éviter | Dire plutôt |
|---|---|
| Feature, tâche, ticket | Besoin ou évolution |
| Module, service, brique | Conteneur ou composant |
| Bounded context, sous-domaine | Domaine |
| Critère d'acceptation | Règle ou scénario |
| Diff | Constat ou écart (« diff Git » reste réservé au code) |
| Contexte, seul | Budget mental ou fenêtre de tokens |
