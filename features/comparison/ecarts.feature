# language: fr
@comparison.delta @framing.intent
Fonctionnalité: Comparer l'intention au constat

  Règle: Ce qui a changé sans être annoncé est signalé

    @COMPARISON-18
    Scénario: L'agent touche un composant de plus
      Étant donné une intention qui annonce « Facture »
      Quand la branche change « Facture » et « Envoi »
      Alors « Envoi » est signalé comme non annoncé

    @COMPARISON-19
    Scénario: Un scénario n'était pas prévu
      Étant donné une intention qui annonce le scénario FACTURE-1
      Quand la branche ajoute FACTURE-1 et FACTURE-2
      Alors FACTURE-2 est signalé comme non annoncé

  Règle: Ce qui est annoncé mais absent est signalé

    @COMPARISON-20
    Scénario: L'agent n'a pas tout fait
      Étant donné une intention qui annonce « Facture » et le scénario FACTURE-1
      Quand la branche ne change que « Facture »
      Alors FACTURE-1 est signalé comme annoncé, mais absent

  Règle: On sait toujours si la comparaison a été faite

    @COMPARISON-21
    Scénario: Tout correspond
      Étant donné une intention qui annonce « Facture »
      Quand la branche ne change que « Facture »
      Alors le constat dit qu'il n'y a aucun écart

    @COMPARISON-22
    Scénario: L'agent n'a pas écrit d'intention
      Étant donné une branche sans intention
      Quand je demande le constat
      Alors il dit que les écarts ne peuvent pas être calculés
