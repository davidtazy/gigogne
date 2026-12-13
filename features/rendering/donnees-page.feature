# language: fr
@rendering.page_data
Fonctionnalité: Produire les données de la page

  Règle: La page reçoit le détail de ce qui a changé

    @RENDERING-1
    Scénario: Un composant modifié liste ses fichiers
      Étant donné une carte où « Facture » couvre « src/billing »
      Et « src/billing/total.rs » modifié entre « v1 » et « v2 »
      Quand je demande les données de la page entre « v1 » et « v2 »
      Alors « Facture » y est modifié, avec le fichier modifié « src/billing/total.rs »

  Règle: La page reçoit aussi ce qui n'a pas changé

    @RENDERING-2
    Scénario: Un composant inchangé sert de contexte
      Étant donné une carte où « Noyau » couvre « src/core »
      Et où « Facture » couvre « src/billing »
      Et « src/core/app.rs » identique dans « v1 » et « v2 »
      Et « src/billing/total.rs » modifié entre « v1 » et « v2 »
      Quand je demande les données de la page entre « v1 » et « v2 »
      Alors « Noyau » y est inchangé, avec 1 fichier

  Règle: La page reçoit les changements hors de la carte

    @RENDERING-3
    Scénario: Un fichier non rangé a été supprimé
      Étant donné une carte où « Facture » couvre « src/billing »
      Et « notes.txt » supprimé entre « v1 » et « v2 »
      Quand je demande les données de la page entre « v1 » et « v2 »
      Alors « notes.txt » y est non rangé et supprimé
