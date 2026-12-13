# language: fr
@guidance.guide
Fonctionnalité: Donner à l'agent des méthodes d'analyse

  Règle: Les skills viennent avec Gigogne, sans rien télécharger

    @GUIDANCE-11
    Scénario: Les skills sont installés avec le guide
      Étant donné un projet
      Quand j'installe Gigogne
      Alors « .gigogne/skills » contient « domain-analysis », « coupling-analysis » et « review-fidelity »
      Et il contient aussi leur origine et leurs licences

    @GUIDANCE-12
    Scénario: Une nouvelle version de Gigogne change un skill
      Étant donné un projet avec un ancien skill de Gigogne
      Quand j'installe Gigogne de nouveau
      Alors ce skill est mis à jour
      Et la réponse le dit

  Règle: L'agent ouvre un skill seulement quand il en a besoin

    @GUIDANCE-13
    Scénario: L'agent sait quand ouvrir chaque skill
      Étant donné un projet
      Quand j'installe Gigogne
      Alors le guide demande d'ouvrir « domain-analysis » avant de proposer la carte
      Et il demande d'ouvrir « coupling-analysis » quand une frontière semble fausse
      Et il demande d'ouvrir « review-fidelity » après avoir écrit le test d'un scénario
      Et il précise que le guide l'emporte sur les skills
