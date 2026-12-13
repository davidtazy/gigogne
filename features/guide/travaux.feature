# language: fr
@guidance.guide
Fonctionnalité: Décrire ses travaux au développeur

  Règle: L'agent raconte ses travaux en phrases simples, avant et après le code

    @GUIDANCE-19
    Scénario: L'agent décrit ce qu'il va faire
      Étant donné un projet où Gigogne est installé
      Quand l'agent prépare une évolution en suivant le guide
      Alors il décrit les travaux prévus en phrases simples, sans parler du code

    @GUIDANCE-20
    Scénario: L'agent décrit ce qu'il a fait
      Étant donné une évolution codée
      Quand l'agent prépare la page du résultat en suivant le guide
      Alors il décrit les travaux faits et ce qui n'a pas été fait
      Et il ne modifie pas l'intention
