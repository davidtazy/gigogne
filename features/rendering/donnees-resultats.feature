# language: fr
@rendering.page_data
Fonctionnalité: Donner les résultats de tests à la page

  Règle: Chaque scénario changé porte son résultat

    @RENDERING-21
    Scénario: Un scénario changé a échoué
      Étant donné « PANIER-1 » ajouté entre « v1 » et « v2 »
      Et un rapport où le test de « PANIER-1 » a échoué
      Quand je demande les données de la page entre « v1 » et « v2 »
      Alors « PANIER-1 » y est échoué

    @RENDERING-22
    Scénario: Sans rapport, la page n'affirme rien
      Étant donné « PANIER-1 » ajouté entre « v1 » et « v2 »
      Et aucun rapport de tests
      Quand je demande les données de la page entre « v1 » et « v2 »
      Alors « PANIER-1 » y est sans résultat

  Règle: Une régression est transmise

    @RENDERING-23
    Scénario: Un scénario inchangé échoue
      Étant donné « LIVRAISON-1 » identique dans « v1 » et « v2 »
      Et un rapport où le test de « LIVRAISON-1 » a échoué
      Quand je demande les données de la page entre « v1 » et « v2 »
      Alors « LIVRAISON-1 » y est une régression

  Règle: Un rapport périmé est signalé

    @RENDERING-24
    Scénario: Le code a changé depuis les tests
      Étant donné un rapport « rapport.xml », périmé par « src/total.rs »
      Quand je demande les données de la page entre « v1 » et « v2 »
      Alors « rapport.xml » y est périmé, à cause de « src/total.rs »
