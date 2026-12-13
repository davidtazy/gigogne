# language: fr
@rendering.page
Fonctionnalité: Savoir ce que la page montre

  Règle: La page nomme la branche

    @RENDERING-50
    Scénario: Savoir quelle branche je regarde
      Étant donné la branche « docs/texte-dernier-plein », partie de « main »
      Quand j'ouvre la page
      Alors je lis en haut « Branche docs/texte-dernier-plein, comparée à main »

    @RENDERING-51
    Scénario: Aucune branche n'est ouverte
      Étant donné un projet placé sur un ancien commit, sans branche
      Quand j'ouvre la page
      Alors je lis en haut le numéro court de ce commit au lieu de « HEAD »
