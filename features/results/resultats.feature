# language: fr
@framing.results
Fonctionnalité: Savoir si les scénarios réussissent

  Règle: Le résultat vient du rapport de l'outil de test

    @FRAMING-9
    Scénario: Le test du scénario a réussi
      Étant donné le scénario « PANIER-1 »
      Et un rapport où le test de « PANIER-1 » a réussi
      Quand je demande les résultats
      Alors « PANIER-1 » est réussi

    @FRAMING-10
    Scénario: Un des tests du scénario a échoué
      Étant donné le scénario « PANIER-1 »
      Et un rapport où un test de « PANIER-1 » a réussi et un autre a échoué
      Quand je demande les résultats
      Alors « PANIER-1 » est échoué

    @FRAMING-11
    Scénario: Le scénario n'a pas de test
      Étant donné le scénario « PANIER-1 »
      Et un rapport sans test de « PANIER-1 »
      Quand je demande les résultats
      Alors « PANIER-1 » est non testé

  Règle: Une régression se voit, même hors de l'évolution

    @FRAMING-12
    Scénario: Un scénario inchangé échoue
      Étant donné le scénario « LIVRAISON-1 », que l'évolution n'a pas changé
      Et un rapport où le test de « LIVRAISON-1 » a échoué
      Quand je demande les résultats
      Alors « LIVRAISON-1 » est signalé comme échoué

  Règle: Un rapport périmé ne prouve rien

    @FRAMING-13
    Scénario: Le code a changé depuis les tests
      Étant donné un rapport où le test de « PANIER-1 » a réussi
      Et « src/total.rs » modifié après ce rapport
      Quand je demande les résultats
      Alors « PANIER-1 » est à relancer
      Et « src/total.rs » est cité comme raison
