# ATDD : du besoin au scénario

Procédure détaillée : skill `review-fidelity` (le test reflète-t-il son scénario ?).

## Le cycle

1. **Explorer** : lister les règles, un exemple par règle au moins, et les questions ouvertes.
2. **Demander** : poser au développeur les questions qui bloquent. Ne pas deviner une règle.
3. **Écrire** les scénarios, puis les faire valider. Le développeur les verrouille.
4. **Échouer** : écrire le test d'acceptation et constater l'échec, pour la bonne raison
   (comportement absent, pas erreur de compilation ou de préparation).
5. **Réussir** : avancer par petits cycles unitaires jusqu'à ce que le scénario passe.
6. Passer au scénario suivant. Jamais tous les tests d'abord.

## Un bon scénario

- Porte un identifiant stable (`@EXTRACTION-1`), repris par le test.
- Illustre une seule règle, avec un seul « Quand ».
- Utilise le vocabulaire et des valeurs concrètes.
- Décrit un résultat observable, pas un mécanisme interne.
- Se comprend seul et ne dépend d'aucun autre scénario.
- Se lit par quelqu'un qui n'ouvrira jamais le code.

```gherkin
# language: fr
Fonctionnalité: Ranger les fichiers par domaine

  Règle: Un fichier hors de la carte est signalé

    @EXTRACTION-2
    Scénario: Un fichier n'entre dans aucun domaine
      Étant donné une carte où le domaine « Facturation » couvre le dossier « src/billing »
      Et un fichier « src/mail/send.rs »
      Quand je demande la carte du projet
      Alors « src/mail/send.rs » apparaît comme non rangé
```

À éviter : « Alors la fonction `classify` renvoie `None` » (mécanisme), « Alors cela fonctionne »
(invérifiable), « Quand je charge la carte, puis la compare, puis l'affiche » (trois actions).

## Combien de scénarios

Le cas nominal, les refus et les limites qui comptent pour le métier. Les combinaisons et cas
techniques vont dans les tests unitaires. Plus de cinq scénarios dans une évolution : proposer
un redécoupage.

Un changement sans effet observable (restructuration) n'a pas de nouveau scénario : les
scénarios existants doivent passer sans être modifiés.

## Fidélité du test

- Les valeurs du scénario sont reprises telles quelles.
- Chaque « Alors » correspond à une vérification, et rien n'est vérifié en plus.
- Le système testé n'est pas simulé.
- Le test échouerait si le comportement changeait.
