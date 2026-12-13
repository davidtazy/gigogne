# language: fr
@guidance.guide
Fonctionnalité: Garder une architecture juste

  Règle: La carte suit le code

    @GUIDANCE-1
    Scénario: L'agent contrôle la dérive
      Étant donné un projet
      Quand j'installe Gigogne
      Alors le guide demande de lancer « gigogne check » avant de donner la page

    @GUIDANCE-2
    Scénario: Un nouveau fichier ne passe pas inaperçu
      Étant donné un projet
      Quand j'installe Gigogne
      Alors l'exemple de carte du guide cite les fichiers du Socle un par un
      Et le guide réserve le chemin « . » aux petits scripts

  Règle: Le développeur décide des changements d'architecture

    @GUIDANCE-5
    Scénario: L'agent parle des changements de la carte
      Étant donné un projet
      Quand j'installe Gigogne
      Alors le guide demande de résumer au développeur tout changement de la carte
    @GUIDANCE-3
    Scénario: L'architecture ne convient plus
      Étant donné un projet
      Quand j'installe Gigogne
      Alors le guide dit quels signes doivent faire douter d'une frontière
      Et il demande de proposer le changement au développeur

    @GUIDANCE-4
    Scénario: Changer l'architecture est une évolution à part
      Étant donné un projet
      Quand j'installe Gigogne
      Alors le guide demande de ne changer aucun comportement en même temps
      Et il demande de noter la décision et sa raison
