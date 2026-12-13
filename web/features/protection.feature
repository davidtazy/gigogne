# language: fr
@rendering.page
Fonctionnalité: Voir quels scénarios protègent les composants modifiés

  Règle: Le lien entre un scénario et un composant est déclaré, pas mesuré

    @RENDERING-57
    Scénario: Voir ce qui protège un composant modifié
      Étant donné « Machine à états » modifié, relié à 4 scénarios existants et 5 nouveaux, tous réussis
      Quand j'ouvre la page après le code
      Alors ce composant indique « 4 existants réussis, 5 nouveaux réussis »

    @RENDERING-58
    Scénario: Un composant est modifié sans protection
      Étant donné « Règles de décision » modifié, sans aucun scénario relié
      Quand j'ouvre la page après le code
      Alors je vois en haut que « Règles de décision » est modifié sans protection
