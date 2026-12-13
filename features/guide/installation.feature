# language: fr
@guidance.guide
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

    @FRAMING-20
    Scénario: Les valeurs portent le nom du code
      Étant donné un projet
      Quand j'installe Gigogne
      Alors l'exemple de scénario du guide contient une valeur nommée
      Et le guide demande de reprendre le nom utilisé dans le code

    @FRAMING-21
    Scénario: Les scénarios ont un emplacement
      Étant donné un projet
      Quand j'installe Gigogne
      Alors le guide demande de ranger les scénarios dans « features/ », par domaine

    @FRAMING-23
    Scénario: Le projet a un langage commun
      Étant donné un projet
      Quand j'installe Gigogne
      Alors le guide demande de créer « .gigogne/vocabulary.md » avec le développeur
      Et il demande de le mettre à jour à chaque évolution

    @FRAMING-24
    Scénario: L'évolution touche un comportement sans scénario
      Étant donné un projet
      Quand j'installe Gigogne
      Alors le guide demande d'écrire d'abord les scénarios du comportement actuel
      Et il les limite à ce que l'évolution va modifier
      Et il réserve la reprise d'un domaine entier à une demande du développeur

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

    @FRAMING-22
    Scénario: Le projet a déjà une carte
      Étant donné un projet avec une carte et un ancien guide
      Quand j'installe Gigogne de nouveau
      Alors la réponse dit que le guide est mis à jour
      Et elle ne demande pas de proposer une carte

    @FRAMING-18
    Scénario: La page reste hors de Git
      Étant donné un projet
      Quand j'installe Gigogne
      Alors Git ignore .gigogne/page.html
