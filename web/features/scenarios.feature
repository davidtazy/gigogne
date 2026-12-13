# language: fr
@rendering.page
Fonctionnalité: Lire les scénarios sur la page

  Règle: Ce que j'avais validé et qui a changé se voit sans cliquer

    @RENDERING-16
    Scénario: Un scénario modifié est ouvert
      Étant donné « PANIER-1 » modifié, de « 0 € » à « 5 € »
      Quand j'ouvre la page
      Alors je vois « 0 € » retiré et « 5 € » ajouté

    @RENDERING-17
    Scénario: Un scénario supprimé est ouvert
      Étant donné « PANIER-1 » supprimé, avec l'étape « Quand je paie »
      Quand j'ouvre la page
      Alors « PANIER-1 » est signalé comme supprimé
      Et je vois « Quand je paie »

  Règle: Un nouveau scénario s'ouvre à la demande

    @RENDERING-18
    Scénario: Lire un nouveau scénario
      Étant donné « PANIER-1 » ajouté, avec l'étape « Quand je paie »
      Et la page ouverte, sans étape visible
      Quand j'entre dans « PANIER-1 »
      Alors je vois « Quand je paie »

  Règle: La page reste simple sans scénario

    @RENDERING-19
    Scénario: Un script sans scénario
      Étant donné une évolution sans scénario changé
      Quand j'ouvre la page
      Alors la page ne parle pas de scénarios

  Règle: Ce qui n'a pas pu être lu est signalé

    @RENDERING-20
    Scénario: Un fichier de scénarios est illisible
      Étant donné « panier.feature » illisible
      Quand j'ouvre la page
      Alors « panier.feature » est signalé comme illisible
