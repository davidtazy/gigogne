# language: fr
@guidance.guide
Fonctionnalité: Démarrer sans connaître Gigogne

  Règle: Le développeur demande une évolution, l'agent s'occupe du reste

    @GUIDANCE-21
    Scénario: La première évolution d'un projet sans carte
      Étant donné un projet sans carte où Gigogne vient d'être installé
      Quand l'agent reçoit une demande d'évolution et suit le guide
      Alors il propose d'abord la carte et le langage commun
      Et, une fois qu'ils sont validés, il reprend la demande sans attendre qu'on la répète

    @GUIDANCE-22 @shared.cli
    Scénario: L'installation dit quoi faire ensuite
      Étant donné un projet sans carte
      Quand j'installe Gigogne
      Alors la réponse dit que l'agent lira le guide grâce à AGENTS.md
      Et elle invite à demander directement une évolution, sans parler de la carte
