# language: fr
@guidance.guide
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

  Règle: Un refactor prépare l'évolution, sans changer aucun comportement

    @GUIDANCE-10
    Scénario: Un refactor rendrait l'évolution plus petite
      Étant donné un projet où Gigogne est installé
      Et une évolution qui répète la même modification à plusieurs endroits
      Quand l'agent prépare cette évolution en suivant le guide
      Alors il propose d'abord un refactor à part, puis l'évolution
      Et ce refactor ne change aucun scénario, et tous réussissent encore
      Et c'est le développeur qui choisit
