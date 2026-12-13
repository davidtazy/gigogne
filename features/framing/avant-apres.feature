# language: fr
@framing.scenarios
Fonctionnalité: Voir ce qui a changé dans un scénario

  Règle: Un scénario modifié montre l'avant et l'après

    @FRAMING-6
    Scénario: Le résultat attendu a changé
      Étant donné « PANIER-1 » qui attend « 0 € » dans « v1 » et « 5 € » dans « v2 »
      Quand je demande les scénarios entre « v1 » et « v2 »
      Alors « PANIER-1 » montre « 0 € » retiré et « 5 € » ajouté
      Et ses autres lignes sont inchangées

    @FRAMING-7
    Scénario: Une vérification a disparu
      Étant donné « PANIER-1 » qui perd l'étape « Et je reçois un reçu » entre « v1 » et « v2 »
      Quand je demande les scénarios entre « v1 » et « v2 »
      Alors « PANIER-1 » montre « Et je reçois un reçu » retiré

    @FRAMING-8
    Scénario: Le titre a changé
      Étant donné « PANIER-1 » renommé de « Livraison offerte » en « Livraison payante »
      Quand je demande les scénarios entre « v1 » et « v2 »
      Alors « PANIER-1 » montre l'ancien et le nouveau titre
