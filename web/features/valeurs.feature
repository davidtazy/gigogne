# language: fr
Fonctionnalité: Repérer les valeurs d'un scénario

  Règle: Une valeur nommée se distingue de la phrase

    @RENDERING-38
    Scénario: Une valeur porte un nom
      Étant donné un scénario qui dit « un [import maximal = 1000 W] »
      Quand j'ouvre la page
      Alors « 1000 W » est mis en valeur, avec son nom « import maximal »
      Et les crochets n'apparaissent pas

    @RENDERING-39
    Scénario: Une valeur nommée a changé
      Étant donné un « import maximal » passé de « 1000 W » à « 1200 W »
      Quand j'ouvre la page
      Alors l'ancienne ligne montre « 1000 W »
      Et la nouvelle ligne montre « 1200 W »

  Règle: Les autres textes restent intacts

    @RENDERING-40
    Scénario: Des crochets sans valeur nommée
      Étant donné un scénario qui dit « la liste [rouge, bleu] »
      Quand j'ouvre la page
      Alors je lis « la liste [rouge, bleu] »
