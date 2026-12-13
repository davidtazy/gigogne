# language: fr
@rendering.page
Fonctionnalité: Suivre une évolution depuis un téléphone

  Règle: L'architecture reste un schéma, même sur un petit écran

    @RENDERING-52
    Scénario: Voir l'architecture sur un téléphone
      Étant donné un projet de 5 domaines reliés par des flux
      Quand j'ouvre la page sur un téléphone
      Alors je vois tout le schéma, avec ses flèches, sans faire défiler vers le côté

    @RENDERING-53
    Scénario: Lire les détails du schéma sur un téléphone
      Étant donné un schéma réduit pour tenir sur un téléphone
      Quand je touche « Agrandir »
      Alors le schéma s'affiche en taille normale et je peux le faire glisser
      Et je peux revenir à la vue d'ensemble
