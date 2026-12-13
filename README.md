<img src="docs/logo.png" alt="Logo de Gigogne" width="96">

# Gigogne

Suivre ce que produit un agent de code, **sans lire le code**.

## L'objectif

Un agent écrit vite beaucoup de code. Le relire ligne à ligne prend trop de temps, et l'accepter sans
comprendre fait perdre la maîtrise du projet. Gigogne propose un autre niveau de lecture : une page par
évolution, dans les mots du métier.

- **L'agent** annonce ce qu'il va faire, code, puis dit ce qu'il a fait.
- **Gigogne** compare deux commits et montre ce qui a vraiment changé.
- **Le développeur** décide : il valide le plan avant le code, puis accepte ou non le résultat.

Sur la page, on voit :

- les domaines et les composants du projet, avec ceux qui ont changé ;
- les scénarios ajoutés, modifiés ou supprimés, et le résultat de leurs tests ;
- les comportements existants qui marchent toujours, ou plus ;
- les écarts entre ce que l'agent avait annoncé et ce qu'il a changé ;
- ce que l'agent dit avoir fait, présenté comme une affirmation et non comme une preuve.

Pour rester compréhensible, une évolution vise un seul domaine, trois composants et cinq scénarios au
plus. Au-delà, l'agent propose un découpage et le développeur choisit.

Gigogne fonctionne avec tout agent capable de lire un fichier et de lancer une commande, et avec un
projet écrit dans n'importe quel langage. Il n'appelle aucun LLM.

## Installation

Il faut :

- Linux, ou Windows avec WSL ;
- Git ;
- pour construire Gigogne seulement : Node 22 (22.22.2 ou plus), Rust 1.93 ou plus et un compilateur C.

À la racine de ce dépôt, construis d'abord la page, puis la commande qui la contient :

```sh
cd web
npm ci --ignore-scripts
npm run build
cd ..
cargo build --release
```

Puis installe-la dans `~/.local/bin` :

```sh
install -D -m 755 target/release/gigogne ~/.local/bin/gigogne
gigogne --version
```

Si le terminal ne trouve pas `gigogne`, ajoute ce dossier à ton `PATH`, puis ouvre un nouveau terminal :

```sh
echo 'export PATH="$HOME/.local/bin:$PATH"' >> ~/.bashrc
```

Pour mettre à jour Gigogne, refais ces étapes : le fichier est remplacé.

La page construite, `src/rendering/page.html`, est déjà dans le dépôt. Si tu n'as rien changé dans
`web/`, tu peux donc passer directement à `cargo build --release`, sans Node.

Le fichier `~/.local/bin/gigogne` contient tout ce qu'il faut, page et guide compris : sur une autre
machine du même type, au Linux aussi récent, il suffit de le copier. Seul Git reste nécessaire.

## Getting started

**1. Installer Gigogne dans ton projet**, à la racine de son dépôt Git :

```sh
gigogne init
```

Cette commande :

- écrit dans `.gigogne/` un guide et des méthodes d'analyse pour l'agent ;
- ajoute à la fin de `AGENTS.md` l'instruction de lire ce guide avant de coder, et crée ce fichier s'il
  n'existe pas ;
- ajoute à `CLAUDE.md`, s'il existe, un renvoi vers `AGENTS.md` ;
- ajoute la page générée à `.gitignore`.

Ton texte déjà présent dans ces fichiers est gardé. Relis-les, puis commite-les. Après une mise à jour de
Gigogne, relance `gigogne init` : seuls le guide et les méthodes sont remplacés.

**2. Faire la carte du projet.** Demande à ton agent :

> Lis .gigogne/guide.md, puis propose-moi la carte du projet.

La carte, `.gigogne/domains.yml`, range les fichiers dans des domaines et des composants. L'agent la
propose, tu la valides. Pour la voir, avec les fichiers oubliés :

```sh
gigogne map
```

**3. Demander une évolution**, avec tes mots :

> En suivant .gigogne/guide.md, prépare cette évolution : accorder une remise aux grosses commandes.

L'agent te propose des scénarios, puis te donne la page du plan. Il ne code qu'après ton accord.

**4. Lire le résultat.** Une fois le code écrit, l'agent te donne la page de l'évolution. Pour la
refaire toi-même, dans `.gigogne/page.html` :

```sh
gigogne build main
```

Remplace `main` par la branche de départ. Avec `--tests rapport.xml`, un rapport JUnit, la page dit
aussi si les scénarios réussissent.

## Les commandes

| Commande | Ce qu'elle fait |
|---|---|
| `gigogne init` | Installe ou met à jour le guide de l'agent |
| `gigogne map` | Montre les domaines, les composants et les fichiers non rangés |
| `gigogne check` | Signale ce qui, dans la carte ou les scénarios, ne suit plus le code |
| `gigogne diff main` | Montre dans le terminal ce qui a changé depuis `main` |
| `gigogne scenarios main` | Montre les scénarios changés depuis `main` |
| `gigogne build main` | Écrit la page ; avec `--plan`, celle d'avant le code |

Seul le travail commité est comparé. `gigogne <commande> --help` donne le détail.

## Contribuer

Gigogne est son propre projet pilote : il suit ses propres règles.

- [AGENTS.md](AGENTS.md) : la méthode de travail et les commandes de développement
- [docs/vocabulaire.md](docs/vocabulaire.md) : les mots du projet
- [docs/decisions.md](docs/decisions.md) : les choix et leurs raisons
- [docs/plan.md](docs/plan.md) et [docs/manques.md](docs/manques.md) : ce qui vient ensuite
