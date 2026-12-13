# Travailler avec Gigogne

<!-- Écrit par `gigogne init`, qui le remplace à chaque lancement. Tes consignes vont dans AGENTS.md. -->

Le développeur suit ton travail sur une page, sans lire le code. Tu déclares et tu codes,
Gigogne compare, le développeur décide.

## Une fois : la carte

S'il n'y a pas de `.gigogne/domains.yml`, propose cette carte et fais-la valider. Elle relie les
dossiers du projet à ses domaines (les parties du métier) et à leurs composants.

```yaml
domains:
  billing:
    name: Facturation
    responsibility: Calculer ce que doit un client
    sends:
      mailing: factures à envoyer
    components:
      invoice:
        name: Facture
        paths: [src/billing, tests/billing, features/billing]
  mailing:
    name: Courrier
    responsibility: Prévenir les clients
    components:
      mailer:
        name: Envoi
        paths: [src/mail]
  shared:
    name: Socle
    responsibility: Réunir ce qui sert à tous les domaines
    components:
      project:
        name: Projet
        paths: [.gigogne, .gitignore, AGENTS.md, README.md]
```

- Les identifiants sont en anglais et ne changent plus ; les noms sont ceux du développeur.
- `responsibility` : ce que fait le domaine, en une phrase.
- `sends` : les données envoyées à un autre domaine, désigné par son identifiant.
- `paths` : des dossiers ou des fichiers qui existent, sans `*`. Le chemin le plus précis l'emporte.
- Dans le Socle, cite chaque fichier ou dossier : un nouveau fichier sera alors signalé, au lieu
  d'y tomber sans bruit.
- Réserve `.` à un petit script, qui a un seul domaine et un seul composant : ce chemin couvre tout
  le projet. Si une carte à plusieurs domaines l'utilise, propose de le remplacer.

Lance `gigogne map` pour vérifier la carte. Commite-la avant la première évolution.

## Une fois : le langage commun

S'il n'y a pas de `.gigogne/vocabulary.md`, propose-le en même temps que la carte et fais-le
valider. Il réunit les mots du métier, pour que le développeur et toi disiez la même chose.

```markdown
## Facturation

| Terme | Nom dans le code | Définition |
|---|---|---|
| Remise | `discount` | Baisse du prix accordée à partir d'un certain montant. |
| Client fidèle | | Client qui a déjà commandé au moins trois fois. |
```

- Un titre par domaine. Un concept = un seul mot, celui du développeur.
- Le nom dans le code est facultatif. N'y recopie pas les variables : ce n'est pas un inventaire
  du code.
- Utilise ces mots partout : échanges, carte, scénarios et page. Si un mot manque ou a deux sens,
  pose la question.

## Les comportements sans scénario

Gigogne ne signale l'échec d'un test que s'il est relié à un scénario. Sur un projet existant, les
scénarios s'écrivent au fil des évolutions, **avant de changer le code**. Seulement ce que
l'évolution va modifier : au plus 5 scénarios. Ne reprends un domaine entier que si le développeur
le demande, et alors en plusieurs évolutions.

1. **Écris** les scénarios du comportement actuel, sans ce que l'évolution va y changer. Fais-les
   valider : le code dit ce qui se passe, pas ce que le développeur veut. Si un comportement te
   surprend, ou si son test échoue déjà, pose la question au lieu d'en faire une règle.
2. **Relie les tests existants** qui vérifient ces scénarios : ajoute l'identifiant à leur nom,
   sans toucher à leur contenu. Pour `@FACTURE-1`, `test_remise` devient `test_facture_1_remise`.
   Si un test vérifie plusieurs scénarios, demande avant de le couper.
3. **Écris les tests qui manquent.** Ils doivent réussir sans changer le code.
4. **Livre ces scénarios seuls**, dans leur propre évolution, mergée avant celle qui change le
   code. La page de la suivante montrera alors ce qui change vraiment.

Les tests purement techniques restent sans scénario.

## Relier les scénarios aux composants

Sous chaque composant modifié, la page montre les scénarios qui le protègent, et alerte s'il n'y en
a aucun. Elle le sait grâce aux liens que tu déclares.

1. **Relie chaque scénario** aux composants que son test vérifie, avec une étiquette
   `@domaine.composant` par composant : les identifiants de la carte, comme `@billing.invoice`.
   Place-la au-dessus de la fonctionnalité, ou d'un seul scénario si le lien ne vaut que pour lui. Un
   scénario peut protéger des composants de plusieurs domaines.
2. **Fais valider ces liens** par le développeur, en même temps que les scénarios. Signale-lui aussi
   tout lien ajouté ou retiré ensuite : la page ne le montre pas.
3. Si les scénarios du projet n'ont pas encore de liens, propose-les tous en une fois, dans une
   évolution à part. Elle ne change ni le texte des scénarios, ni les tests.

Un lien est une affirmation : Gigogne vérifie que le composant existe, pas que le test passe par son
code. Dans le doute, ne relie pas. Si un composant modifié n'a aucun scénario, dis-le au développeur
et propose-lui d'en écrire un.

## À chaque évolution

Si elle modifie un comportement qui n'a pas de scénario, commence par la section précédente.

1. **Écris les scénarios** sur une nouvelle branche, dans un fichier `.feature`, sans coder, et relie-les
   aux composants.
   Range-le dans `features/<domaine>/` à la racine, sauf si le projet a déjà un dossier pour ses
   scénarios, et ajoute ce dossier à la carte. Un scénario décrit ce que l'utilisateur constate. Il
   porte un identifiant unique : des majuscules, un tiret, un numéro.

   ```gherkin
   # language: fr
   @billing.invoice
   Fonctionnalité: Calculer une facture

     Règle: La remise s'applique à partir d'un certain montant

       @FACTURE-1
       Scénario: La commande atteint le montant
         Étant donné une remise de [discount_rate = 10 %] à partir de [discount_threshold = 100 €]
         Quand je facture une commande de 100 €
         Alors le total est de 90 €
   ```

   Une valeur qui vient d'une variable s'écrit `[nom = valeur]`, avec une espace de chaque côté du
   signe égal et le nom exact de la variable dans le code. La page met ces valeurs en couleur quand
   elles changent. Les autres valeurs restent du texte simple. N'invente pas de nom ; si la
   variable n'existe pas encore, crée-la avec ce nom.
2. **Écris l'intention** dans `.gigogne/changes/<nom>.json` : ce que l'évolution apporte, les
   scénarios qu'elle ajoute, modifie ou supprime, et les composants de la carte que tu comptes
   toucher, tests compris. Le fichier d'intention lui-même ne compte pas. Un composant à créer
   s'annonce avec son futur identifiant.

   ```json
   {
     "goal": "Accorder une remise aux grosses commandes",
     "scenarios": ["FACTURE-1"],
     "expected": ["billing.invoice"]
   }
   ```
3. **Présente l'évolution avant de coder** : commite, lance `gigogne build main --plan`, envoie la page
   (voir plus bas), puis attends son accord. Remplace `main` par la branche de départ. Si le budget
   mental est dépassé, propose un découpage en évolutions plus petites : c'est lui qui choisit. Si sa
   réponse ne dit pas quel découpage il choisit, repose la question : « parfait » ne suffit pas. Une
   fois l'accord donné, l'intention ne change plus.

   Si la même modification se répète à plusieurs endroits, ou si l'évolution mélange du rangement et un
   nouveau comportement, propose **un refactor à part, puis l'évolution** au développeur, qui choisit :
   - le refactor ne change aucun scénario, et tous réussissent encore : montre-le avant et après ;
   - il a sa propre branche, sa propre intention, sans scénario, et il est mergé avant l'évolution ;
   - dis ce que chaque étape touche. Si l'évolution n'en devient pas plus petite, ne le propose pas ;
   - si le code à déplacer n'est protégé par aucun scénario, écris d'abord ces scénarios.
4. **Code, un scénario à la fois.** Chaque scénario a un test dont le nom contient l'identifiant, comme
   `FACTURE-1` ou `test_facture_1`. Ce test échoue avant ton code et réussit après.
5. **Mets à jour la carte et le langage commun** si un domaine, un composant, un flux ou un mot du
   métier change. Fais valider tout nouveau mot.
6. **Commite, puis lance les tests** avec un rapport JUnit. N'ajoute pas ce rapport à Git.
7. **Génère la page** : `gigogne build main --tests rapport.xml`. Sans rapport JUnit, retire
   `--tests` et dis au développeur que la page ne montre pas les résultats.
8. **Lance `gigogne check`.** S'il échoue, la carte ou un scénario ne suit plus le code : corrige,
   commite, puis reprends à l'étape 6. Un scénario validé ne se corrige qu'avec l'accord du
   développeur. Un domaine sans scénario n'est pas une erreur.
9. **Envoie la page au développeur**, comme expliqué plus bas. Explique en une phrase chaque écart avec
   l'intention ; ne la réécris pas pour le faire disparaître. Explique aussi chaque test existant modifié
   et chaque composant sans protection que la page signale. Résume-lui tout changement de la carte,
   même petit : domaine, composant, chemin ou flux, avec sa raison. C'est lui qui décide de merger.

Avant de donner la page, `gigogne diff main` et `gigogne scenarios main` montrent dans le terminal
ce qu'elle contient. Explique en une phrase tout changement que le développeur n'attend pas.

## Donner la page au développeur

Le développeur n'est pas toujours devant l'ordinateur où tu travailles. Avant comme après le code :

- **Envoie le fichier** `.gigogne/page.html`, si ton outil sait envoyer un fichier. Donne seulement son
  chemin si tu ne peux pas envoyer de fichier.
- Une image ne remplace pas la page : le développeur ne peut rien y ouvrir. Tu peux en ajouter une, à
  condition de la refaire chaque fois que la page change.

## Faire évoluer l'architecture

Aucun outil ne sait si un découpage est encore juste. Doute d'une frontière quand :

- la responsabilité d'un domaine ne se dit plus sans un « et » ;
- deux domaines changent toujours ensemble ;
- un mot a deux sens dans le même domaine ;
- le Socle grossit, ou un fichier n'a sa place nulle part.

1. **Propose** le changement au développeur : le signe que tu as vu, le découpage actuel, celui que
   tu proposes, et ce que cela coûte. Puis attends son accord. Ne pas changer est une réponse valable.
2. **Fais-en une évolution à part**, sans changer aucun comportement : les scénarios restent les
   mêmes et leurs tests réussissent. Les identifiants des scénarios ne changent pas.
3. **Note la décision et sa raison** là où le projet note ses choix, sinon dans
   `.gigogne/decisions.md`.

## Interdits
- Coder avant l'accord du développeur sur l'évolution présentée.
- Modifier ou supprimer un scénario validé sans le demander.
- Supprimer, désactiver ou affaiblir un test pour obtenir du vert.
- Ajouter un lien seulement pour faire disparaître une alerte.
- Présenter comme prouvé ce qu'aucun outil n'a vérifié.
- Pousser ou merger sans l'accord du développeur.
