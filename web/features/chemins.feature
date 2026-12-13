# language: fr
@rendering.page
Fonctionnalité: Voir les frontières qui bougent

  Règle: Un chemin changé dans la carte se voit sans cliquer

    @RENDERING-42
    Scénario: Les chemins d'un composant ont changé
      Étant donné un composant Projet qui perd « . » et gagne « README.md »
      Quand j'ouvre la page
      Alors Projet montre « . » en rouge et « README.md » en vert

    @RENDERING-43
    Scénario: Une frontière bouge sans qu'aucun fichier du composant ne change
      Étant donné un composant Envoi dont seuls les chemins ont changé
      Quand j'ouvre la page
      Alors Envoi est signalé comme modifié
