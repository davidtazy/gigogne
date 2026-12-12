# Indépendance vis-à-vis de l'agent et du LLM

Exigence : Gigogne fonctionne avec n'importe quel agent capable de **lire et écrire des
fichiers et lancer une commande**. Un humain sans agent doit aussi pouvoir l'utiliser.

## Règles de conception

1. **Aucun appel à un LLM dans Gigogne.** Ni clé d'API, ni fournisseur, ni modèle à configurer.
2. **L'interface est la CLI et des fichiers.** MCP, plugins ou hooks propres à un agent peuvent
   venir en complément, jamais comme condition.
3. **Même entrée, même sortie.** Le résultat ne dépend pas de l'agent utilisé.
4. **Automatiser par Git et la CI**, communs à tous, plutôt que par les hooks d'un agent.
5. **Formats simples** : YAML et JSON, champs peu nombreux et en anglais, schéma publié.
6. **Sorties courtes** : seulement ce qui demande une action. Option `--json` et codes de retour stables.
7. **Erreurs qui guident** : dire ce qui est faux, où, et un exemple valide. Un petit modèle doit
   pouvoir se corriger sans autre documentation.

   ```
   intent.json : domaine « biling » inconnu. Domaines connus : billing, identity.
   ```

8. **Ne pas faire confiance à l'agent.** Les garde-fous sont vérifiés par Gigogne et la CI, pas
   par la seule consigne.

## Instructions aux agents

`AGENTS.md` est la source unique. Les fichiers propres à un outil ne font qu'y renvoyer :
`CLAUDE.md` contient `@AGENTS.md`, et `.claude/skills` est un lien vers `.agents/skills`.
Pour un outil qui ne lit pas `AGENTS.md`, lui demander de le lire au début de la session.

La prise en charge de `AGENTS.md` et des skills varie selon les outils et évolue vite : vérifier
leur documentation avant d'ajouter un renvoi.

## Comment le prouver

- Tests de la CLI sans aucun agent.
- Avant la fin de l'étape 1 : la même évolution réalisée avec deux agents de fournisseurs
  différents, dont un petit modèle. Comparer alertes, erreurs de format et tokens.
