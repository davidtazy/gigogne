# language: fr
@rendering.page
Fonctionnalité: Lire ce que l'agent dit de ses travaux

  Règle: On lit ce que l'agent compte faire, puis ce qu'il dit avoir fait

    @RENDERING-59
    Scénario: Lire les travaux prévus avant de coder
      Étant donné une intention qui décrit deux travaux
      Quand j'ouvre la page avant de coder
      Alors je lis ces deux travaux sous l'objectif

    @RENDERING-60
    Scénario: Lire les travaux faits après le code
      Étant donné une évolution dont l'agent a décrit les travaux faits
      Quand j'ouvre la page après le code
      Alors je lis l'objectif et les travaux faits
      Et la page dit que ce texte vient de l'agent et n'est pas vérifié

    @RENDERING-61
    Scénario: L'agent n'a rien décrit
      Étant donné une évolution dont l'agent n'a pas décrit les travaux faits
      Quand j'ouvre la page après le code
      Alors la page dit que la description manque
