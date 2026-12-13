# language: fr
@comparison.delta
Fonctionnalité: Comparer les chemins de la carte

  Règle: Déplacer une frontière se voit

    @COMPARISON-15
    Scénario: Un composant couvre d'autres chemins
      Étant donné un composant Projet qui couvre « . »
      Quand la branche le remplace par « README.md »
      Alors le constat montre « . » retiré et « README.md » ajouté à Projet

    @COMPARISON-16
    Scénario: Un chemin change de composant
      Étant donné un chemin « src/fax » rangé dans Facture
      Quand la branche le range dans Envoi
      Alors le constat montre « src/fax » retiré de Facture et ajouté à Envoi

  Règle: Ce qui n'a pas changé n'est pas montré

    @COMPARISON-17
    Scénario: La carte n'a pas changé
      Étant donné une branche qui modifie seulement du code
      Quand je demande le constat
      Alors il ne parle pas des chemins de la carte
