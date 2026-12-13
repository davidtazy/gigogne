# language: fr
@rendering.page
Fonctionnalité: Voir le diff d'un fichier

  Règle: Le code est le dernier niveau de lecture, montré seulement si on le demande

    @RENDERING-62
    Scénario: Voir le diff d'un fichier modifié
      Étant donné une évolution où une ligne de « total.rs » est remplacée
      Quand je clique sur « total.rs »
      Alors je vois l'ancienne ligne retirée et la nouvelle ajoutée, avec leurs numéros
      Et un second clic referme le diff

    @RENDERING-63
    Scénario: Voir un fichier ajouté ou supprimé
      Étant donné une évolution qui ajoute « taxe.rs » et supprime « ancien.rs »
      Quand je clique sur chacun
      Alors toutes les lignes de « taxe.rs » sont ajoutées, et celles d'« ancien.rs » retirées

    @RENDERING-64
    Scénario: Voir le diff d'une seule fonction
      Étant donné une carte qui range les fonctions de « facture.py »
      Et une évolution qui change « total » et « envoyer »
      Quand je clique sur « facture.py#total »
      Alors je vois seulement les lignes changées de « total »

  Règle: La page reste lisible et dit ce qu'elle ne montre pas

    @RENDERING-65
    Scénario: Un diff trop long est coupé
      Étant donné un fichier dont le diff dépasse [max_diff_lines = 500]
      Quand je clique sur ce fichier
      Alors je vois les 500 premières lignes
      Et la page dit combien de lignes sont cachées

    @RENDERING-66
    Scénario: Un fichier n'est pas du texte
      Étant donné une évolution qui change une image
      Quand je clique sur cette image
      Alors la page dit que son contenu ne peut pas être affiché

  Règle: La taille d'un changement se voit sans l'ouvrir

    @RENDERING-67
    Scénario: Voir combien de lignes ont changé
      Étant donné une évolution qui ajoute 2 lignes à « total.rs » et en supprime 1
      Quand j'entre dans son composant, sans ouvrir le diff
      Alors je vois « +2 −1 » à côté de « total.rs »
