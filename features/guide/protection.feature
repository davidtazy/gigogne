# language: fr
@guidance.guide
Fonctionnalité: Relier les scénarios aux composants qu'ils protègent

  Règle: L'agent déclare les liens, le développeur les valide

    @GUIDANCE-9
    Scénario: L'agent relie chaque scénario à ses composants
      Étant donné un projet
      Quand j'installe Gigogne
      Alors le guide demande de relier chaque scénario aux composants que son test vérifie
      Et il demande de faire valider ces liens par le développeur
      Et il interdit d'ajouter un lien seulement pour faire disparaître une alerte
