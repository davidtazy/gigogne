# language: fr
@guidance.guide
Fonctionnalité: Choisir entre ranger des fichiers et ranger des fonctions

  Règle: L'agent conseille, le développeur choisit

    @GUIDANCE-14
    Scénario: Un fichier d'un petit projet sert à deux domaines
      Étant donné un projet où Gigogne est installé
      Et un projet de quelques fichiers sources, dont un sert à deux domaines
      Quand l'agent prépare la carte en suivant le guide
      Alors il conseille de ranger les fonctions de ce fichier, et dit pourquoi
      Et il présente aussi le rangement par fichier
      Et c'est le développeur qui choisit

    @GUIDANCE-15
    Scénario: Un fichier d'un plus gros projet sert à deux domaines
      Étant donné un projet où Gigogne est installé
      Et un projet de nombreux fichiers sources, dont un sert à deux domaines
      Quand l'agent prépare la carte en suivant le guide
      Alors il garde le rangement par fichier
      Et il propose de séparer ce fichier en deux

    @GUIDANCE-18
    Scénario: Gigogne ne sait pas lire le langage d'un script
      Étant donné un projet où Gigogne est installé
      Et un script dans un langage que Gigogne ne sait pas lire
      Quand l'agent prépare la carte en suivant le guide
      Alors il range le fichier entier
      Et il propose au développeur de demander une évolution de Gigogne pour ce langage

  Règle: Le rangement par fonction suit le code

    @GUIDANCE-16
    Scénario: L'agent ajoute une fonction au script
      Étant donné un projet où Gigogne est installé
      Et un script dont la carte range les fonctions
      Quand l'agent code une nouvelle fonction en suivant le guide
      Alors il la range dans la carte, sans renommer les autres
      Et il le dit au développeur

    @GUIDANCE-17
    Scénario: Le script devient un plus gros projet
      Étant donné un projet où Gigogne est installé
      Et un script dont la carte range les fonctions, qui a maintenant de nombreux fichiers
      Quand l'agent fait évoluer l'architecture en suivant le guide
      Alors il propose de revenir au rangement par fichier
