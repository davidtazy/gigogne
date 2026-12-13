# language: fr
@rendering.page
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
      Étant donné un « too_much_import_watts » passé de « 1000 W » à « 1200 W »
      Quand j'ouvre la page
      Alors la phrase apparaît une seule fois, sans couleur
      Et « 1000 W » est en rouge, suivi de « 1200 W » en vert

    @RENDERING-41
    Scénario: La phrase a changé avec sa valeur
      Étant donné une phrase dont un mot et une valeur nommée ont changé
      Quand j'ouvre la page
      Alors l'ancienne phrase est en rouge, en entier
      Et la nouvelle est en vert, en entier

  Règle: Les autres textes restent intacts

    @RENDERING-40
    Scénario: Des crochets sans valeur nommée
      Étant donné un scénario qui dit « la liste [rouge, bleu] »
      Quand j'ouvre la page
      Alors je lis « la liste [rouge, bleu] »
