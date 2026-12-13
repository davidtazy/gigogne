# language: fr
@rendering.page
Fonctionnalité: Lire les résultats de tests sur la page

  Règle: Un échec se voit sans cliquer

    @RENDERING-25
    Scénario: Un nouveau scénario a échoué
      Étant donné « PANIER-1 » ajouté et échoué, avec l'étape « Quand je paie »
      Quand j'ouvre la page
      Alors « PANIER-1 » est signalé comme échoué
      Et je vois « Quand je paie »

    @RENDERING-26
    Scénario: Un scénario inchangé échoue
      Étant donné la régression « LIVRAISON-1 »
      Quand j'ouvre la page
      Alors « LIVRAISON-1 » est signalé comme régression

  Règle: Un résultat ne s'affiche que s'il est prouvé

    @RENDERING-27
    Scénario: Un nouveau scénario a réussi
      Étant donné « PANIER-1 » ajouté et réussi
      Quand j'ouvre la page
      Alors « PANIER-1 » est signalé comme réussi

    @RENDERING-28
    Scénario: Le rapport de tests est périmé
      Étant donné « PANIER-1 » ajouté et à relancer
      Et un rapport périmé par « src/total.rs »
      Quand j'ouvre la page
      Alors « PANIER-1 » est signalé comme à relancer
      Et « src/total.rs » est cité comme raison

    @RENDERING-29
    Scénario: Aucun rapport n'est fourni
      Étant donné « PANIER-1 » ajouté, sans résultat
      Quand j'ouvre la page
      Alors la page dit qu'aucun résultat de test n'est fourni
