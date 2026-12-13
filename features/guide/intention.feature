# language: fr
Fonctionnalité: Décider avant que le code soit écrit

  Règle: L'agent annonce ce qu'il compte faire

    @GUIDANCE-6
    Scénario: L'agent présente l'évolution avant de coder
      Étant donné un projet
      Quand j'installe Gigogne
      Alors le guide demande d'écrire l'intention et de donner la page avant de coder
      Et il demande de proposer un découpage si le budget mental est dépassé
