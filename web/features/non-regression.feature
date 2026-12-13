# language: fr
@rendering.page
Fonctionnalité: Voir que les comportements existants marchent toujours

  Règle: Seul un scénario vérifié compte comme réussi

    @RENDERING-54
    Scénario: Les comportements existants marchent toujours
      Étant donné 12 scénarios qui existaient avant la branche, tous réussis
      Quand j'ouvre la page après le code
      Alors je lis en haut « Non-régression : 12 comportements existants sur 12 réussis »

    @RENDERING-55
    Scénario: Un comportement existant n'a pas été vérifié
      Étant donné 12 scénarios existants, dont 2 sans résultat de test
      Quand j'ouvre la page après le code
      Alors je vois une alerte avec le nom de ces 2 scénarios

    @RENDERING-56
    Scénario: Un test existant a été modifié
      Étant donné une évolution qui modifie le test d'un scénario existant
      Quand j'ouvre la page après le code
      Alors ce scénario est signalé « test modifié, à justifier »
