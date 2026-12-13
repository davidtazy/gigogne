# language: fr
@rendering.page
Fonctionnalité: Présenter l'évolution avant de coder

  Règle: On voit ce que l'agent compte faire

    @RENDERING-44
    Scénario: Voir ce que l'agent compte toucher
      Étant donné une intention « Corriger la demande manuelle », qui annonce « Page web »
      Quand j'ouvre la page avant de coder
      Alors je lis « Corriger la demande manuelle » en haut
      Et « Page web » est signalé comme prévu

    @RENDERING-47
    Scénario: Un composant sera créé
      Étant donné une intention qui annonce un composant absent de la carte
      Quand j'ouvre la page avant de coder
      Alors il est signalé comme nouveau

  Règle: Une évolution trop grosse se voit avant d'être codée

    @RENDERING-45
    Scénario: L'évolution est trop grosse
      Étant donné une intention qui annonce 5 composants dans 2 domaines
      Quand j'ouvre la page avant de coder
      Alors je vois « 5 composants sur 3 » et « 2 domaines sur 1 », signalés comme dépassés

    @RENDERING-46
    Scénario: L'évolution tient dans le budget mental
      Étant donné une intention qui annonce 2 composants du même domaine
      Quand j'ouvre la page avant de coder
      Alors je vois « 2 composants sur 3 », sans alerte
