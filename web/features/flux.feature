# language: fr
@rendering.page
Fonctionnalité: Voir les flux qui ont changé

  Règle: Un flux changé se voit sans cliquer

    @RENDERING-34
    Scénario: Un flux est nouveau
      Étant donné un nouveau flux « scénarios » de « Cadrage » à « Comparaison »
      Quand j'ouvre la page
      Alors la flèche « scénarios » est signalée comme ajoutée

    @RENDERING-35
    Scénario: Les données d'un flux ont changé
      Étant donné un flux de « Cadrage » à « Comparaison », passé de « scénarios » à « intentions »
      Quand j'ouvre la page
      Alors la flèche est signalée comme modifiée
      Et je vois « scénarios » et « intentions »

    @RENDERING-36
    Scénario: Un flux a disparu
      Étant donné un flux « scénarios » supprimé entre « Cadrage » et « Comparaison »
      Quand j'ouvre la page
      Alors la flèche « scénarios » est signalée comme supprimée

  Règle: Un flux inchangé reste discret

    @RENDERING-37
    Scénario: Aucun flux n'a changé
      Étant donné un flux inchangé de « Cadrage » à « Comparaison »
      Quand j'ouvre la page
      Alors aucune flèche n'est signalée
