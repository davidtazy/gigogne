# language: fr
@rendering.generation
Fonctionnalité: Générer la page d'une évolution

  Règle: La page montre l'évolution demandée

    @RENDERING-9
    Scénario: La page contient l'évolution
      Étant donné une carte où « Facture » couvre « src/billing »
      Et « src/billing/total.rs » modifié entre « v1 » et « v2 »
      Quand je génère la page entre « v1 » et « v2 »
      Alors la page contient « Facture », modifié

  Règle: La page s'ouvre partout

    @RENDERING-10
    Scénario: Un seul fichier suffit
      Étant donné une évolution entre « v1 » et « v2 »
      Quand je génère la page entre « v1 » et « v2 »
      Alors elle ne dépend d'aucun autre fichier ni d'Internet
