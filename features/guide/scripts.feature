# language: fr
@guidance.guide
Fonctionnalité: Garder une carte précise pour un script

  Règle: Quand un fichier sert à plusieurs domaines, la carte range ses fonctions

    @GUIDANCE-14
    Scénario: L'agent propose la carte d'un script
      Étant donné un projet où Gigogne est installé
      Et un script dont un seul fichier sert à deux domaines
      Quand l'agent propose la carte en suivant le guide
      Alors il range chaque fonction du fichier dans un composant
      Et il ne renomme aucune fonction pour Gigogne
      Et il fait valider ce rangement par le développeur

    @GUIDANCE-15
    Scénario: L'agent ajoute une fonction au script
      Étant donné un projet où Gigogne est installé
      Et un script dont la carte range les fonctions
      Quand l'agent code une nouvelle fonction en suivant le guide
      Alors il la range dans la carte
      Et il le dit au développeur
