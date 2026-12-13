# language: fr
Fonctionnalité: Décider avant que le code soit écrit

  Règle: L'agent annonce ce qu'il compte faire

    @GUIDANCE-6
    Scénario: L'agent présente l'évolution avant de coder
      Étant donné un projet
      Quand j'installe Gigogne
      Alors le guide demande d'écrire l'intention et de donner la page avant de coder
      Et il demande de proposer un découpage si le budget mental est dépassé

    @GUIDANCE-8
    Scénario: Le choix du découpage n'est pas clair
      Étant donné un projet
      Quand j'installe Gigogne
      Alors le guide demande de reposer la question si le développeur n'a pas choisi de découpage

  Règle: Le développeur voit la page, pas un résumé

    @GUIDANCE-7
    Scénario: Le développeur peut ouvrir la page où qu'il soit
      Étant donné un projet
      Quand j'installe Gigogne
      Alors le guide demande d'envoyer le fichier de la page, avant et après le code
      Et il n'accepte le chemin seul que si l'agent ne peut pas envoyer de fichier
      Et il précise qu'une image ne remplace pas la page
