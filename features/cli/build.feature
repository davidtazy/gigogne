# language: fr
@rendering.generation @extraction.inventory
Fonctionnalité: Générer la page d'une évolution

  Règle: La page est toujours celle de la dernière demande

    @RENDERING-11
    Scénario: Régénérer remplace la page
      Étant donné une page déjà générée entre « v1 » et « v2 »
      Quand je génère la page entre « v2 » et « v3 »
      Alors la page montre l'évolution de « v2 » à « v3 »

    @RENDERING-12
    Scénario: Un commit inconnu ne casse pas la page
      Étant donné une page déjà générée entre « v1 » et « v2 »
      Quand je génère la page entre « v1 » et « inconnu »
      Alors une erreur nomme « inconnu »
      Et la page précédente est intacte
