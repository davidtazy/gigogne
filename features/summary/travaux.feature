# language: fr
@framing.intent @shared.cli
Fonctionnalité: Lire ce que l'agent dit de ses travaux

  Règle: Ce qui est prévu et ce qui est fait sont deux textes séparés

    @FRAMING-25
    Scénario: L'agent décrit les travaux prévus
      Étant donné une intention qui décrit les travaux « Ajouter le calcul de la TVA »
      Quand je compare la branche à « main »
      Alors je lis « Ajouter le calcul de la TVA » dans les travaux prévus

    @FRAMING-26
    Scénario: L'agent décrit les travaux faits
      Étant donné une évolution dont l'agent dit avoir fait « La TVA est calculée par ligne »
      Quand je compare la branche à « main »
      Alors je lis « La TVA est calculée par ligne » dans les travaux faits
      Et les travaux prévus n'ont pas changé

    @FRAMING-27
    Scénario: La description des travaux faits est illisible
      Étant donné une évolution dont la description des travaux faits est illisible
      Quand je compare la branche à « main »
      Alors un avertissement cite le fichier
      Et les écarts sont quand même calculés
