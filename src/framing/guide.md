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
        paths: [src/billing, tests/billing]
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
        paths: [.]
```

- Les identifiants sont en anglais et ne changent plus ; les noms sont ceux du développeur.
- `responsibility` : ce que fait le domaine, en une phrase.
- `sends` : les données envoyées à un autre domaine, désigné par son identifiant.
- `paths` : des dossiers ou des fichiers, sans `*`. Le chemin le plus précis l'emporte ; `.`
  couvre tout le reste.
- Un petit script : un seul domaine et un seul composant, avec `paths: [.]`.

Lance `gigogne map` pour vérifier la carte. Commite-la avant la première évolution.

## À chaque évolution

1. **Écris les scénarios** dans un fichier `.feature`, puis attends que le développeur les valide.
   Un scénario décrit ce que l'utilisateur constate, jamais le code. Il porte un identifiant
   unique : des majuscules, un tiret, un numéro.

   ```gherkin
   # language: fr
   Fonctionnalité: Calculer une facture

     Règle: La remise s'applique à partir de 100 €

       @FACTURE-1
       Scénario: Une commande de 100 €
         Étant donné une commande de 100 €
         Quand je demande la facture
         Alors le total est de 90 €
   ```

2. **Code sur une branche.** Chaque scénario a un test dont le nom contient l'identifiant, comme
   `FACTURE-1` ou `test_facture_1`. Ce test échoue avant ton code et réussit après.
3. **Mets la carte à jour** si un domaine, un composant ou un flux change.
4. **Commite, puis lance les tests** avec un rapport JUnit. N'ajoute pas ce rapport à Git.
5. **Génère la page** : `gigogne build main --tests rapport.xml`. Remplace `main` par la branche
   de départ. Sans rapport JUnit, retire `--tests` et dis au développeur que la page ne montre
   pas les résultats.
6. **Donne au développeur** le chemin de `.gigogne/page.html`. C'est lui qui décide de merger.

Avant de donner la page, `gigogne diff main` et `gigogne scenarios main` montrent dans le terminal
ce qu'elle contient. Explique en une phrase tout changement que le développeur n'attend pas.

## Interdits

- Modifier ou supprimer un scénario validé sans le demander.
- Supprimer, désactiver ou affaiblir un test pour obtenir du vert.
- Présenter comme prouvé ce qu'aucun outil n'a vérifié.
- Pousser ou merger sans l'accord du développeur.
