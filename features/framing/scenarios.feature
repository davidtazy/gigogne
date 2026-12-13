# language: fr
@framing.scenarios
Fonctionnalité: Voir les scénarios d'une évolution

  Règle: On voit les scénarios qui ont changé

    @FRAMING-1
    Scénario: Un nouveau scénario
      Étant donné le scénario « PANIER-1 » ajouté entre « v1 » et « v2 »
      Quand je demande les scénarios entre « v1 » et « v2 »
      Alors « PANIER-1 » est ajouté

    @FRAMING-2
    Scénario: Une valeur a changé dans un scénario
      Étant donné « PANIER-1 » qui attend « 10 € » dans « v1 » et « 12 € » dans « v2 »
      Quand je demande les scénarios entre « v1 » et « v2 »
      Alors « PANIER-1 » est modifié

    @FRAMING-3
    Scénario: Un scénario a disparu
      Étant donné le scénario « PANIER-1 » supprimé entre « v1 » et « v2 »
      Quand je demande les scénarios entre « v1 » et « v2 »
      Alors « PANIER-1 » est supprimé

  Règle: Ce qui n'a pas changé n'encombre pas

    @FRAMING-4
    Scénario: Un scénario change de fichier
      Étant donné « PANIER-1 » déplacé, sans autre changement, entre « v1 » et « v2 »
      Quand je demande les scénarios entre « v1 » et « v2 »
      Alors aucun scénario n'a changé

  Règle: Un fichier illisible est signalé

    @FRAMING-5
    Scénario: Un fichier de scénarios contient une erreur
      Étant donné « panier.feature » illisible dans « v2 »
      Et le scénario « LIVRAISON-1 » ajouté entre « v1 » et « v2 »
      Quand je demande les scénarios entre « v1 » et « v2 »
      Alors « panier.feature » est signalé comme illisible
      Et « LIVRAISON-1 » est ajouté
