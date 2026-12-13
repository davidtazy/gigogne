# language: fr
@comparison.delta
Fonctionnalité: Comparer deux commits

  Règle: Un composant est ajouté, supprimé ou modifié

    @COMPARISON-1
    Scénario: Un composant apparaît
      Étant donné une carte où « Facture » couvre « src/billing »
      Et « src/billing/total.rs » ajouté entre « v1 » et « v2 »
      Quand je compare « v1 » et « v2 »
      Alors « Facture » est ajouté

    @COMPARISON-2
    Scénario: Un composant disparaît
      Étant donné une carte où « Facture » couvre « src/billing »
      Et « src/billing/total.rs » supprimé entre « v1 » et « v2 »
      Quand je compare « v1 » et « v2 »
      Alors « Facture » est supprimé

    @COMPARISON-3
    Scénario: Le contenu d'un fichier change
      Étant donné une carte où « Facture » couvre « src/billing »
      Et « src/billing/total.rs » modifié entre « v1 » et « v2 »
      Quand je compare « v1 » et « v2 »
      Alors « Facture » est modifié, avec 1 fichier modifié

  Règle: Ce qui n'a pas changé n'est pas montré

    @COMPARISON-4
    Scénario: Un seul composant sur deux a changé
      Étant donné une carte où « Noyau » couvre « src/core »
      Et où « Facture » couvre « src/billing »
      Et « src/core/app.rs » identique dans « v1 » et « v2 »
      Et « src/billing/total.rs » modifié entre « v1 » et « v2 »
      Quand je compare « v1 » et « v2 »
      Alors seul « Facture » apparaît

  Règle: Un fichier déplacé modifie les deux composants

    @COMPARISON-5
    Scénario: Un fichier change de composant
      Étant donné une carte où « Facture » couvre « src/billing »
      Et où « Remboursement » couvre « src/refund »
      Et « src/billing/total.rs » identique dans « v1 » et « v2 »
      Et « src/refund/partial.rs » identique dans « v1 » et « v2 »
      Et « src/billing/rate.rs » déplacé vers « src/refund/rate.rs » entre « v1 » et « v2 »
      Quand je compare « v1 » et « v2 »
      Alors « Facture » est modifié, avec 1 fichier supprimé
      Et « Remboursement » est modifié, avec 1 fichier ajouté
