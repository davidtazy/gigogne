# Stratégie de test

Procédure détaillée : skill `tdd` (boucle rouge / vert, bons et mauvais tests, simulations).

## Choisir la couche

Prendre la couche **la plus basse** capable de révéler le défaut redouté.

| Zoom | Couche | Sert à vérifier | Ne sert pas à |
|---|---|---|---|
| 1. Système | E2E | Un parcours essentiel aboutit | Énumérer les cas |
| 2. Conteneur | Contrat, intégration | Les pièces se comprennent ; la base, Git ou les fichiers répondent comme prévu | Vérifier les règles métier |
| 3. Composant | Acceptation | Une règle métier, par son scénario | Couvrir toutes les combinaisons |
| 4. Code | Unitaire | Cas limites et calculs | Figer l'implémentation |

## Choisir la forme

| Forme | Quand |
|---|---|
| Pyramide | La logique métier domine |
| Diamant | Les échanges dominent : peu de logique propre, beaucoup d'intégrations |

Les pourcentages publiés varient selon les sources. S'en servir comme repère, jamais comme
objectif : une forme juste avec des tests creux ne protège de rien.

À signaler : plus d'E2E que d'intégration, un même cas vérifié à toutes les couches, une règle
métier vérifiée seulement en E2E.

## Écrire un test

- Vérifier un comportement par une interface publique.
- La valeur attendue vient du scénario ou d'un exemple connu, jamais du calcul testé.
- Ne simuler qu'aux frontières : réseau, horloge, hasard, parfois fichiers.
- Ni attente fixe, ni ordre imposé, ni état partagé.
- Un test instable est un défaut : le corriger ou le signaler, pas le relancer.

## Juger la qualité des tests

La couverture dit ce qui a été exécuté, pas ce qui a été vérifié. Le mutation testing, limité au
code modifié, révèle les tests creux.

## Pour Gigogne

Forme : pyramide.

| Couche | Outil | Portée |
|---|---|---|
| Unitaire | `cargo test`, Vitest | Rangement, comparaison, alertes ; composants Vue |
| Acceptation | cucumber-rs | Scénarios `.feature`, via l'interface publique du moteur |
| Intégration | `cargo test` | Vrais dépôts Git temporaires |
| Contrat | Schéma JSON | JSON du moteur lu par la page |
| E2E | Playwright | Un ou deux parcours : ouvrir la page, zoomer |
| Mutation | cargo-mutants, à évaluer | Code modifié, à partir de l'étape 4 |
