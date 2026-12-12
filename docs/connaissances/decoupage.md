# Découper : domaines et évolutions

Procédures détaillées : skills `domain-analysis` (frontières), `coupling-analysis`
(dépendances), `tactical-ddd` (modèle à l'intérieur d'un domaine).

## Trouver les domaines

1. Relever les mots du métier, pas les noms techniques.
2. Regrouper ce qui partage le même vocabulaire **et** change ensemble.
3. Chercher où un mot change de sens : c'est une frontière.
4. Vérifier chaque domaine : une phrase suffit à dire sa responsabilité, sans « et ».
5. L'écrire dans la carte (`responsibility`), avec les données envoyées aux autres domaines (`sends`).
6. Faire valider la carte par le développeur.

Signaux d'un mauvais découpage :
- un domaine porte un nom de couche technique (`utils`, `api`, `models`) ;
- une évolution courante touche presque toujours deux domaines ;
- la même règle est écrite à deux endroits ;
- Socle grossit.

Un petit projet a un seul domaine. Ne pas en inventer d'autres pour faire joli.

## Relier les domaines

- Un domaine expose un contrat, jamais son modèle interne.
- Deux éléments qui changent ensemble vivent ensemble. Deux éléments éloignés ne partagent qu'un contrat.
- Un couplage fort n'est critique que s'il est aussi distant et volatil.

## Modéliser à l'intérieur

- Les règles vivent avec les données qu'elles protègent.
- Préférer les objets valeur : immuables, validés à la construction.
- Nommer les opérations avec le vocabulaire (`lock`, pas `setStatus`).
- Appliquer les motifs DDD seulement s'ils protègent une vraie règle. Gigogne transforme surtout
  des données : événements de domaine, dépôts et agrégats y seront rarement utiles.

## Découper un besoin en évolutions

Chaque évolution : un domaine, dans le budget mental, mergeable seule sans rien casser.

| Axe | À privilégier quand |
|---|---|
| Par domaine | Plusieurs métiers sont touchés (choix par défaut) |
| Par scénario | Un seul domaine, beaucoup de règles |
| Préparer, puis changer | Une restructuration est mêlée à un nouveau comportement |
| Données d'abord | Une migration est risquée |
| Contrat d'abord | Deux conteneurs évoluent ensemble |

Recommander **un** axe, avec au plus une alternative et son inconvénient.

## Quand le développeur dit « trop gros »

1. Proposer un axe de redécoupage.
2. Vérifier que les évolutions mises bout à bout redonnent exactement le code de départ, et
   que les tests passent à chaque étape.
3. Poser une seule question : « Qu'est-ce qui était difficile à suivre ? »
4. Proposer de baisser la limite concernée. Si la cause est la page ou la carte, corriger
   celles-ci et laisser le budget inchangé.

Après une série d'évolutions acceptées sans difficulté (dix, valeur de départ), proposer d'augmenter une limite d'un cran.
