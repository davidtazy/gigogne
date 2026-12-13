# language: fr
@rendering.page
Fonctionnalité: Lire une évolution sur la page

  Règle: Ce qui a changé ressort de ce qui n'a pas changé

    @RENDERING-4
    Scénario: Un composant modifié à côté d'un composant inchangé
      Étant donné une évolution où « Facture » est modifié et « Noyau » inchangé, dans le même domaine
      Quand j'ouvre la page
      Alors « Facture » est signalé comme modifié
      Et « Noyau » est en retrait

  Règle: On descend dans les boîtes pour voir le détail

    @RENDERING-5
    Scénario: Voir les fichiers d'un composant
      Étant donné une évolution où « total.rs » est modifié dans « Facture »
      Et la page ouverte, sans fichier visible
      Quand j'entre dans « Facture »
      Alors je vois « total.rs », signalé comme modifié

    @RENDERING-6
    Scénario: Un domaine inchangé reste fermé
      Étant donné une évolution où le domaine « Courrier » est inchangé
      Quand j'ouvre la page
      Alors je vois « Courrier », mais pas ses composants

  Règle: Un projet simple donne une page simple

    @RENDERING-7
    Scénario: Un script n'a qu'une boîte
      Étant donné une évolution du script « sauvegarde », sans carte
      Quand j'ouvre la page
      Alors je vois une seule boîte, « sauvegarde »

  Règle: Les fichiers hors de la carte sont signalés

    @RENDERING-8
    Scénario: Un fichier non rangé a changé
      Étant donné une évolution où « notes.txt », non rangé, est supprimé
      Quand j'ouvre la page
      Alors « notes.txt » apparaît parmi les fichiers non rangés
