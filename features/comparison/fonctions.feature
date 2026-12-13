# language: fr
@comparison.delta @extraction.map @extraction.functions
Fonctionnalité: Comparer les fonctions d'un script

  Règle: Seul le composant de la fonction changée est modifié

    @COMPARISON-25
    Scénario: Une seule fonction du script change
      Étant donné un script « facture.py » où « Facture » couvre « total » et « Envoi » couvre « send »
      Et un commit suivant qui ne change que le contenu de « total »
      Quand je compare les deux commits
      Alors « Facture » est modifié
      Et « Envoi » n'a pas changé
