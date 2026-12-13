# language: fr
@rendering.page_data
Fonctionnalité: Donner les scénarios à la page

  Règle: La page reçoit les scénarios changés en entier

    @RENDERING-13
    Scénario: Un nouveau scénario se lit en entier
      Étant donné « PANIER-1 » ajouté entre « v1 » et « v2 », avec les étapes « Quand je paie » et « Alors je reçois un reçu »
      Quand je demande les données de la page entre « v1 » et « v2 »
      Alors « PANIER-1 » y est ajouté, avec ses 2 étapes

    @RENDERING-14
    Scénario: Un scénario modifié garde l'avant et l'après
      Étant donné « PANIER-1 » qui attend « 0 € » dans « v1 » et « 5 € » dans « v2 »
      Quand je demande les données de la page entre « v1 » et « v2 »
      Alors « PANIER-1 » y est modifié, avec « 0 € » retiré et « 5 € » ajouté

  Règle: Ce que Gigogne n'a pas pu lire est signalé

    @RENDERING-15
    Scénario: Un fichier de scénarios est illisible
      Étant donné « panier.feature » illisible dans « v2 »
      Quand je demande les données de la page entre « v1 » et « v2 »
      Alors « panier.feature » y est signalé comme illisible
