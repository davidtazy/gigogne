# language: fr
@comparison.delta
Fonctionnalité: Comparer les flux entre domaines

  Règle: Un flux est ajouté, supprimé ou modifié

    @COMPARISON-6
    Scénario: Un flux apparaît
      Étant donné que « Cadrage » n'envoie rien à « Comparaison » dans « v1 »
      Et que « Cadrage » envoie « scénarios » à « Comparaison » dans « v2 »
      Quand je compare les flux de « v1 » et « v2 »
      Alors le flux de « Cadrage » à « Comparaison » est ajouté

    @COMPARISON-7
    Scénario: Un flux disparaît
      Étant donné que « Cadrage » envoie « scénarios » à « Comparaison » dans « v1 »
      Et que « Cadrage » n'envoie rien à « Comparaison » dans « v2 »
      Quand je compare les flux de « v1 » et « v2 »
      Alors le flux de « Cadrage » à « Comparaison » est supprimé

    @COMPARISON-8
    Scénario: Les données envoyées changent
      Étant donné que « Cadrage » envoie « scénarios » à « Comparaison » dans « v1 »
      Et que « Cadrage » envoie « intentions » à « Comparaison » dans « v2 »
      Quand je compare les flux de « v1 » et « v2 »
      Alors le flux de « Cadrage » à « Comparaison » est modifié, de « scénarios » à « intentions »

  Règle: Un flux inchangé n'est pas montré

    @COMPARISON-9
    Scénario: Rien ne change entre deux domaines
      Étant donné que « Cadrage » envoie « scénarios » à « Comparaison » dans « v1 »
      Et que « Cadrage » envoie « scénarios » à « Comparaison » dans « v2 »
      Quand je compare les flux de « v1 » et « v2 »
      Alors aucun flux n'a changé
