# language: fr
@extraction.map
Fonctionnalité: Ranger les fichiers d'un projet par domaine

  Règle: Un fichier appartient au composant qui couvre son dossier

    @EXTRACTION-1
    Scénario: Les fichiers sont rangés par domaine et composant
      Étant donné une carte où le composant « Facture » du domaine « Facturation » couvre « src/billing/invoice »
      Et un projet contenant « src/billing/invoice/total.rs »
      Quand je demande la carte du projet
      Alors « Facturation » contient le composant « Facture » avec 1 fichier

  Règle: Le dossier le plus précis l'emporte

    @EXTRACTION-2
    Scénario: Un dossier est couvert par deux composants
      Étant donné une carte où « Noyau » couvre « src »
      Et où « Facture » couvre « src/billing »
      Et un projet contenant « src/billing/total.rs »
      Quand je demande la carte du projet
      Alors « Facture » contient 1 fichier
      Et « Noyau » contient 0 fichier

  Règle: Un fichier hors de la carte est signalé

    @EXTRACTION-3
    Scénario: Un fichier n'entre dans aucun composant
      Étant donné une carte où « Facture » couvre « src/billing »
      Et un projet contenant « src/mail/send.rs »
      Quand je demande la carte du projet
      Alors « src/mail/send.rs » apparaît comme non rangé

  Règle: Un projet sans carte forme un seul domaine

    @EXTRACTION-4
    Scénario: Un simple script n'a pas besoin de carte
      Étant donné un projet « sauvegarde » sans carte
      Et un projet contenant « backup.sh »
      Quand je demande la carte du projet
      Alors le seul domaine est « sauvegarde », avec 1 fichier
