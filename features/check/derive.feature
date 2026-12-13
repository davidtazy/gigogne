# language: fr
@comparison.check @extraction.map @framing.scenarios
Fonctionnalité: Contrôler que la carte et les scénarios suivent le code

  Règle: Une dérive prouvée fait échouer le contrôle

    @COMPARISON-10
    Scénario: Un chemin de la carte n'existe plus
      Étant donné une carte qui cite « src/fax », un dossier supprimé
      Quand je contrôle le projet
      Alors « src/fax » est signalé comme introuvable
      Et le contrôle échoue

    @COMPARISON-11
    Scénario: Un fichier n'est rangé nulle part
      Étant donné un fichier « src/new.rs » que la carte ne couvre pas
      Quand je contrôle le projet
      Alors « src/new.rs » est signalé comme non rangé
      Et le contrôle échoue

    @COMPARISON-12
    Scénario: Une valeur porte un nom absent du code
      Étant donné un scénario qui contient « [max_wats = 1000 W] »
      Et un code où « max_wats » n'existe pas
      Quand je contrôle le projet
      Alors « max_wats » est signalé comme introuvable
      Et le contrôle échoue

    @COMPARISON-23
    Scénario: Un scénario cite un composant qui n'existe pas
      Étant donné un scénario relié à « heating.inconnu », absent de la carte
      Quand je lance « gigogne check »
      Alors il échoue et cite ce scénario

  Règle: La carte suit les fonctions d'un script

    @COMPARISON-26
    Scénario: Une nouvelle fonction n'est pas rangée
      Étant donné un script « facture.py » dont la carte range chaque fonction
      Et une nouvelle fonction « refund », absente de la carte
      Quand je lance « gigogne check »
      Alors il échoue et cite « facture.py#refund » comme non rangé

    @COMPARISON-27
    Scénario: Une fonction rangée a disparu
      Étant donné un script « facture.py » dont la carte range chaque fonction
      Et la fonction « total » renommée en « compute_total »
      Quand je lance « gigogne check »
      Alors il échoue et cite « facture.py#total » comme introuvable

  Règle: Un manque accepté est seulement signalé

    @COMPARISON-13
    Scénario: Un domaine n'a aucun scénario
      Étant donné un domaine « Courrier » sans scénario
      Quand je contrôle le projet
      Alors « Courrier » est signalé comme sans scénario
      Et le contrôle réussit

    @COMPARISON-24
    Scénario: Un domaine est protégé par un scénario rangé ailleurs
      Étant donné un domaine « Courrier » sans fichier de scénarios
      Et un scénario de « Facturation » relié à un composant de « Courrier »
      Quand je lance « gigogne check »
      Alors « Courrier » n'est pas signalé comme sans scénario

    @COMPARISON-14
    Scénario: Rien n'a dérivé
      Étant donné un projet dont la carte et les scénarios sont à jour
      Quand je contrôle le projet
      Alors la réponse dit que tout est à jour
      Et le contrôle réussit
