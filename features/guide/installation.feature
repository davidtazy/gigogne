# language: fr
Fonctionnalité: Installer Gigogne dans un projet

  Règle: L'agent du projet sait comment travailler avec Gigogne

    @FRAMING-14
    Scénario: Un projet sans consigne
      Étant donné un projet sans fichier AGENTS.md
      Quand j'installe Gigogne
      Alors AGENTS.md demande de lire .gigogne/guide.md
      Et ce guide explique comment écrire la carte et les scénarios

    @FRAMING-17
    Scénario: Un outil lit son propre fichier
      Étant donné un CLAUDE.md qui dit « Répondre court »
      Quand j'installe Gigogne
      Alors CLAUDE.md dit toujours « Répondre court »
      Et il renvoie à AGENTS.md

    @FRAMING-19
    Scénario: Un projet a déjà des tests
      Étant donné un projet
      Quand j'installe Gigogne
      Alors le guide explique comment relier les tests existants à des scénarios

  Règle: L'installation n'abîme pas le projet

    @FRAMING-15
    Scénario: Un projet a déjà ses consignes
      Étant donné un AGENTS.md qui dit « Parler français »
      Quand j'installe Gigogne
      Alors AGENTS.md dit toujours « Parler français »
      Et il demande de lire .gigogne/guide.md

    @FRAMING-16
    Scénario: Gigogne est déjà installé
      Étant donné un projet où Gigogne est installé
      Quand j'installe Gigogne de nouveau
      Alors aucun fichier du projet n'a changé

    @FRAMING-18
    Scénario: La page reste hors de Git
      Étant donné un projet
      Quand j'installe Gigogne
      Alors Git ignore .gigogne/page.html
