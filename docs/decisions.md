# Décisions

Statut : **validé** par le développeur, ou **proposé** par l'agent et encore discutable.

| # | Décision | Pourquoi | Statut |
|---|---|---|---|
| 1 | L'agent ne dessine rien ; les outils extraient les faits | Économie de tokens, et l'agent n'est pas juge de son propre travail | validé |
| 2 | Une évolution = un domaine = une merge request | Limiter la charge mentale | validé |
| 3 | Domaine = bounded context | Simplicité | validé |
| 4 | Un composant appartient à un seul domaine ; le partagé va dans Socle | Pas d'ambiguïté sur la carte | validé |
| 5 | « Critère » disparaît au profit de règle et scénario | Un seul mot par concept | validé |
| 6 | Le budget mental monte ou descend ; l'agent propose, le développeur décide | Un budget qui ne fait que baisser produirait trop de petites merge requests | validé |
| 7 | Le budget personnel n'est ni publié ni comparé | Il fausserait la calibration s'il servait d'indicateur | proposé |
| 8 | Moteur et CLI en Rust, un seul exécutable | Utilisable sur n'importe quel projet sans imposer d'environnement | validé |
| 9 | Page en Vue 3, TypeScript et Vite, un seul HTML intégré à l'exécutable | S'ouvre sans serveur ; Node sert au développement, pas à l'usage | validé |
| 10 | Le moteur et la page ne communiquent que par un JSON | Contrat testable, interface remplaçable | validé |
| 11 | Le HTML généré (`.gigogne/page.html`) n'est pas versionné ; la CI le régénère | Évite les conflits et les pages périmées | validé |
| 12 | Gigogne est son propre projet pilote | Chaque manque se voit immédiatement | validé |
| 13 | Chaque merge request est aussi contrôlée avec la dernière version mergée de Gigogne | Un bug pourrait se cacher lui-même | proposé |
| 14 | Gigogne fonctionne avec n'importe quel agent et LLM | Voir `connaissances/independance-agent.md` | validé |
| 15 | GitLab pour les merge requests et la publication de la page | `glab` est installé ; à confirmer | proposé |
| 16 | Forme de test de Gigogne : pyramide | Le cœur est de la logique pure (comparer, ranger, alerter) | proposé |
| 17 | Le Socle ne compte pas dans la limite de domaines ; ses composants comptent dans celle des composants | Presque chaque évolution touche la ligne de commande | validé |
| 18 | Sans carte, un projet forme un seul domaine qui porte le nom de son dossier | Un simple script doit donner une vue très simple | validé |
| 19 | Le composant Projet (documentation, configuration, dépendances) compte dans le budget mental | Choix du développeur ; chaque évolution y écrit son intention, il reste donc deux composants pour le code | validé |
| 20 | La carte actuelle s'applique aux commits passés | Sinon, réorganiser la carte ferait croire que le code a changé | validé |
| 21 | Pour un fichier disparu que la carte actuelle ne couvre plus, la carte de son époque s'applique ; la carte actuelle décide pour les fichiers qui existent encore | Nommer les composants supprimés sans signaler de faux changements quand seule la carte change | validé |
| 22 | La page montre en gris les composants inchangés ; `gigogne diff` en texte ne les montre pas | La page donne le contexte, le texte reste court pour l'agent | validé |
| 23 | Sur la page, le zoom ouvre les boîtes sur place, les unes dans les autres | L'ensemble reste visible | validé |
| 24 | La page compilée, sans données, est commitée dans `src/rendering/page.html` | Installer Gigogne ne demande pas Node ; un test signale une page périmée | proposé |
| 25 | Les scénarios et leurs résultats passent avant les écarts | Savoir si l'évolution fonctionne rassure plus que savoir si l'agent a débordé | validé |
| 26 | Un scénario est reconnu par son identifiant (`@PANIER-1`), sinon par le titre de sa fonctionnalité et le sien | Il reste le même s'il change de fichier ; les projets sans identifiant fonctionnent aussi | proposé |
| 27 | Sur la page, les scénarios viennent après l'architecture ; ceux qui sont modifiés ou supprimés sont ouverts | Choix du développeur ; ce qu'il avait validé et qui a changé se voit sans cliquer | validé |
| 28 | Les résultats de tests sont lus dans un rapport JUnit | La plupart des outils de test savent le produire, quel que soit le langage | validé |
| 29 | Si un fichier a changé depuis le rapport, ses résultats sont remplacés par « à relancer » ; `.gigogne` et les fichiers `.md` ne comptent pas | Un « réussi » périmé ne prouve rien ; écrire la documentation ne change pas le code | validé, sauf les exceptions : proposé |
| 30 | Sur la page, les régressions sont au début des scénarios, pas avant l'architecture | Choix du développeur ; tout ce qui concerne les tests est au même endroit | validé |
| 31 | Les responsabilités et les flux entre domaines sont déclarés dans la carte (`responsibility`, `sends`) ; la page dit qu'ils ne sont pas vérifiés | Aucun outil ne les déduit pour tous les langages ; les vérifier d'après le code viendra si c'est utile | validé |
| 32 | Un flux est reconnu par ses deux domaines ; on compare la carte de chaque commit, pas la carte actuelle | Changer les données envoyées modifie le flux, sans en créer un autre ; la carte actuelle effacerait les différences | proposé |
| 33 | `gigogne init` écrit `.gigogne/guide.md` et ajoute à `AGENTS.md` un renvoi vers lui | Les consignes du projet restent intactes, le guide se met à jour en relançant la commande, et l'agent ne le charge que s'il code | contenu du guide : validé ; emplacement : proposé |
| 34 | Un test existant est relié à un scénario en ajoutant l'identifiant à son nom, un domaine à la fois et dans une évolution à part | Rien de nouveau à lire pour Gigogne, le contenu du test reste intact, et les évolutions suivantes ne montrent pas ces scénarios comme nouveaux | validé |
| 35 | Dans un scénario, une valeur nommée s'écrit `[nom = valeur]`, avec le nom de la variable dans le code ; une valeur sans variable reste du texte simple | Choix du développeur, après avoir d'abord retenu un nom métier : on retrouve la variable, et Gigogne pourra vérifier que le nom existe. `<…>` est réservé par Gherkin aux exemples | validé |
| 36 | Le guide demande de ranger les scénarios dans `features/<domaine>/` à la racine, sauf si le projet a déjà un dossier pour eux | Séparés du code, faciles à trouver pour le développeur ; Gigogne les lit où qu'ils soient | validé |
| 37 | Sur un projet existant, les scénarios du comportement actuel sont écrits avant chaque évolution, seulement pour ce qu'elle va modifier ; un domaine entier n'est repris que si le développeur le demande | Valider d'un coup des dizaines de scénarios sur du code que personne ne change coûterait plus que cela n'apporte | validé |
| 38 | Le langage commun d'un projet est dans `.gigogne/vocabulary.md` ; le nom dans le code y est facultatif, et une variable n'a pas à y figurer | Il réunit les mots du métier, pas l'inventaire du code | validé |
| 39 | Le guide pour les agents a son propre domaine, Accompagnement (`guidance`) | Il couvre toute la boucle, pas seulement le cadrage, et change avec les retours des essais | validé |
| 40 | `gigogne check` échoue sur ce qui est prouvé (chemin ou nom introuvable, fichier non rangé) et signale sans échouer ce qui est accepté (domaine sans scénario) | La CI peut le lancer sans bloquer un projet existant, dont les scénarios s'écrivent au fil des évolutions | validé |
| 41 | La dérive se traite à trois niveaux : faits (outil), signaux comme des domaines qui changent ensemble (outil, puis discussion), jugement (l'agent propose, le développeur décide) | Un outil ne sait pas si une responsabilité est encore juste | validé |
| 42 | Le guide demande une évolution à part pour changer l'architecture, sans changer de comportement, et de noter la décision ; le chemin `.` est réservé aux petits scripts | Un déplacement mêlé à un changement ne se relit pas ; avec `.`, un nouveau fichier n'est jamais signalé | validé |
| 43 | Gigogne montre les chemins que la branche change dans la carte, au lieu de compter sur l'agent pour le dire | Essai sur soft_solar_router : l'agent a déplacé une frontière sans en parler, et le constat ne le montrait pas | validé |
| 44 | Les tests sans scénario, en échec ou modifiés, sont traités à l'étape 3, avec la pyramide des tests | Choix du développeur | validé |
| 45 | Gigogne génère la page d'intention ; l'agent écrit seulement l'intention et les scénarios. C'est la même page avant et après le code | Même présentation quel que soit l'agent, pas de tokens dépensés en HTML, et une évolution trop grosse se voit avant d'être codée | validé |
| 46 | La protection d'un composant vient de liens déclarés entre scénarios et composants, sans mesure de couverture. La non-régression compte les scénarios que la branche ne change pas | Choix du développeur : un modèle simple, qui ne dépend pas du langage | validé |
| 47 | Le guide des agents est en anglais. Il ne dit rien de la langue des échanges | Choix du développeur : c'est l'utilisateur qui décide comment l'agent lui parle | validé |
| 48 | `gigogne init` installe `domain-analysis`, `coupling-analysis` et `review-fidelity` dans `.gigogne/skills`, depuis le binaire. Le guide dit quand les ouvrir et l'emporte sur eux | Le binaire reste autonome, et l'agent ne charge un skill que s'il sert. `tactical-ddd` pousse à compliquer, `tdd` répète le guide | validé |
| 49 | La carte peut ranger les fonctions d'un fichier, citées par leur nom : `fichier#fonction`. Dès qu'elle en cite une, elle doit toutes les citer | Choix du développeur, plutôt qu'un préfixe imposé : le code garde ses noms, et une nouvelle fonction ne passe pas inaperçue | validé |
| 50 | Ranger par fonction est réservé aux petits projets, environ cinq fichiers sources. L'agent conseille, le développeur choisit | Au-delà, un fichier qui sert à deux domaines doit plutôt être séparé | validé |
