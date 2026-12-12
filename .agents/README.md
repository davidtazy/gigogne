# Skills installés

Copiés le 2026-12-12, sans modification, après lecture intégrale. Uniquement du Markdown, aucun script.
Les documents de `docs/` l'emportent en cas de conflit.

| Skill | Origine | Commit | Licence |
|---|---|---|---|
| `domain-analysis` | https://github.com/tech-leads-club/agent-skills | `790fa0e` | CC-BY-4.0, Tech Leads Club |
| `coupling-analysis` | https://github.com/tech-leads-club/agent-skills | `790fa0e` | CC-BY-4.0, Tech Leads Club |
| `tactical-ddd` | https://github.com/tech-leads-club/agent-skills | `790fa0e` | CC-BY-4.0, Tech Leads Club |
| `tdd` | Matt Pocock, copie reprise de https://github.com/KunoLu/640-skills | `149797d` | MIT |
| `review-fidelity` | https://github.com/mpiton/agentic-atdd | `af065e9` | MIT |

Textes des licences : `.agents/licenses/`. CC-BY-4.0 : https://creativecommons.org/licenses/by/4.0/

## Adaptations à connaître

- `domain-analysis` distingue sous-domaine et bounded context ; ici, les deux sont un **domaine**.
- `tactical-ddd` recommande un événement après chaque changement d'état ; ici, seulement si c'est utile.
- `tdd` renvoie aux skills `codebase-design` et `code-review`, non installés : ignorer ces renvois.
- `tdd` demande de valider les points de test ; ici, valider les scénarios suffit pour l'acceptation.

## Examinés et écartés

| Skill | Raison |
|---|---|
| `gherkin-bdd` (KunoLu) | Bonnes règles, mais chinois par défaut et lié à d'autres skills |
| `bdd-testing` (pantheon-org) | Centré sur Cucumber pour JavaScript |
| `test-driven-development` (pantheon-org) | Redondant avec `tdd`, plus volumineux |
| `testing-strategy` (srstomp) | Orienté API et web JavaScript ; renvoie à d'autres skills |
| `testing-strategies` (ancoleman) | Proportions présentées comme des règles, sans source |
| `red-cycle` (mpiton) | Dépend des issues GitHub ; seul le principe est repris |
| `ddd-architecture-coach` (jed1978) | Environ 190 Ko avec ses références, et pas de lecture intégrale |
