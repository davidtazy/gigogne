# language: fr
@extraction.map @extraction.functions
Fonctionnalité: Ranger les fonctions d'un script par domaine

  Règle: La carte peut ranger chaque fonction d'un fichier

    @EXTRACTION-15
    Scénario: Un script sert à deux domaines
      Étant donné un script « facture.py » avec les fonctions « total » et « send »
      Et une carte où « Facture » couvre « facture.py#total » et « Envoi » couvre « facture.py#send »
      Quand je demande la carte du projet
      Alors « Facture » contient seulement la fonction « total »
      Et « Envoi » contient seulement la fonction « send »

  Règle: Une classe se range avec tout son contenu

    @EXTRACTION-16
    Scénario: Une classe contient deux méthodes
      Étant donné un script « facture.py » avec une classe « Mailer » qui contient « send » et « retry »
      Et une carte où « Envoi » couvre « facture.py#Mailer »
      Quand je demande la carte du projet
      Alors « Envoi » contient « Mailer/send » et « Mailer/retry »

  Règle: Gigogne lit les fonctions des langages courants, ou dit qu'il ne sait pas

    @EXTRACTION-17
    Scénario: Le script est écrit dans un autre langage courant
      Étant donné le même script écrit en Java, Kotlin, C#, PHP, Ruby, C, C++, Lua, Swift, Scala, Dart, Zig et Solidity
      Et pour chacun, une carte où « Facture » couvre sa fonction « total »
      Quand je demande la carte de chaque projet
      Alors « Facture » contient chaque fois la fonction « total »

    @EXTRACTION-18
    Scénario: Gigogne ne sait pas lire le langage du script
      Étant donné un script « facture.hs » écrit en Haskell
      Et une carte où « Facture » couvre « facture.hs#total »
      Quand je demande la carte du projet
      Alors elle est refusée, en citant « facture.hs » et les langages connus
      Et le message conseille de ranger le fichier entier
