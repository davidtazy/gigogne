# language: fr
@rendering.page
Fonctionnalité: Voir les écarts avec l'intention

  Règle: Ce qui n'était pas annoncé se voit en premier

    @RENDERING-48
    Scénario: L'agent n'a pas fait ce qu'il avait annoncé
      Étant donné une évolution où « Historique » a changé sans être annoncé
      Quand j'ouvre la page après le code
      Alors je vois en haut que « Historique » n'était pas annoncé

    @RENDERING-49
    Scénario: On ne sait pas s'il y a des écarts
      Étant donné une évolution sans intention
      Quand j'ouvre la page après le code
      Alors je vois en haut que les écarts n'ont pas pu être calculés
