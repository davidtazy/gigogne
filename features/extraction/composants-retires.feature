# language: fr
@extraction.map
Fonctionnalité: Retrouver les composants retirés de la carte

  Règle: Un fichier disparu garde le composant que lui donnait la carte de son époque

    @EXTRACTION-8
    Scénario: Un composant retiré garde son nom
      Étant donné un commit « v1 » dont la carte place « src/fax/send.rs » dans « Fax »
      Et « Fax » retiré depuis du code et de la carte
      Quand je demande l'instantané de « v1 »
      Alors « Fax » contient 1 fichier

    @EXTRACTION-9
    Scénario: Un composant qui change de dossier reste le même
      Étant donné un commit « v1 » dont la carte place « src/old/total.rs » dans « Facture »
      Et « Facture » déplacé depuis vers « src/billing »
      Quand je demande l'instantané de « v1 »
      Alors le seul composant est « Facture », avec 1 fichier

  Règle: La carte actuelle décide pour les fichiers qui existent encore

    @EXTRACTION-10
    Scénario: Un composant est retiré de la carte, mais pas du code
      Étant donné un commit « v1 » dont la carte place « src/fax/send.rs » dans « Fax »
      Et « Fax » retiré depuis de la carte, mais pas du code
      Quand je demande l'instantané de « v1 »
      Alors « src/fax/send.rs » apparaît comme non rangé
