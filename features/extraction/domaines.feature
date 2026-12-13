# language: fr
@extraction.map
Fonctionnalité: Décrire les domaines et leurs flux

  Règle: La carte dit à quoi sert chaque domaine

    @EXTRACTION-11
    Scénario: Un domaine a une responsabilité
      Étant donné une carte où « Facturation » a pour responsabilité « Établir les factures »
      Quand je demande la carte du projet
      Alors la responsabilité de « Facturation » est « Établir les factures »

    @EXTRACTION-12
    Scénario: Un domaine n'est pas décrit
      Étant donné une carte où « Facturation » n'a pas de responsabilité
      Quand je demande la carte du projet
      Alors « Facturation » est signalé comme non décrit

  Règle: La carte dit quelles données circulent

    @EXTRACTION-13
    Scénario: Un domaine envoie des données à un autre
      Étant donné une carte où « Commande » envoie « commandes payées » à « Facturation »
      Quand je demande la carte du projet
      Alors un flux « commandes payées » va de « Commande » à « Facturation »

    @EXTRACTION-14
    Scénario: Un flux mène à un domaine inconnu
      Étant donné une carte où « Commande » envoie « commandes payées » à « livraison », absent de la carte
      Quand je demande la carte du projet
      Alors la carte est refusée, en citant « livraison »
