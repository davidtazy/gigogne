# language: fr
@extraction.map @extraction.inventory
Fonctionnalité: Prendre l'instantané d'un commit

  Règle: L'instantané montre le commit, pas le travail en cours

    @EXTRACTION-5
    Scénario: Un fichier ajouté après le commit n'apparaît pas
      Étant donné une carte où « Facture » couvre « src/billing »
      Et un commit « v1 » contenant « src/billing/total.rs »
      Et un fichier « src/billing/tax.rs » ajouté depuis
      Quand je demande l'instantané de « v1 »
      Alors « Facture » contient 1 fichier

  Règle: La carte actuelle s'applique aux commits passés

    @EXTRACTION-6
    Scénario: Le commit date d'avant la carte
      Étant donné un commit « v1 » sans carte, contenant « src/billing/total.rs »
      Et une carte, ajoutée depuis, où « Facture » couvre « src/billing »
      Quand je demande l'instantané de « v1 »
      Alors « Facture » contient 1 fichier

  Règle: Un commit introuvable est expliqué

    @EXTRACTION-7
    Scénario: Le commit demandé n'existe pas
      Étant donné un projet sans commit « v9 »
      Quand je demande l'instantané de « v9 »
      Alors l'erreur indique que « v9 » est introuvable
