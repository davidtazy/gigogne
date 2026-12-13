# language: fr
@rendering.page
Fonctionnalité: Voir les domaines et leurs flux

  Règle: Le premier niveau dit qui fait quoi

    @RENDERING-30
    Scénario: Un domaine montre sa responsabilité
      Étant donné le domaine « Facturation », chargé de « Établir les factures », et le domaine « Commande »
      Quand j'ouvre la page
      Alors le schéma montre « Établir les factures » dans « Facturation »

    @RENDERING-31
    Scénario: Un flux relie deux domaines
      Étant donné « Commande », qui envoie « commandes payées » à « Facturation »
      Quand j'ouvre la page
      Alors une flèche « commandes payées » va de « Commande » à « Facturation »

  Règle: Le schéma mène au détail

    @RENDERING-32
    Scénario: Aller d'un domaine à ses composants
      Étant donné « Facturation » inchangé, avec le composant « Facture »
      Quand je clique sur « Facturation » dans le schéma
      Alors je vois le composant « Facture »

  Règle: Un petit projet garde une page simple

    @RENDERING-33
    Scénario: Un projet d'un seul domaine
      Étant donné un projet avec un seul domaine
      Quand j'ouvre la page
      Alors il n'y a pas de schéma
