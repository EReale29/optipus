<p align="center">
  <img src="assets/logo.svg" width="128" alt="Logo d'Optipus : une pieuvre orange dont les bras se terminent par de petites cases de grille">
</p>

<h1 align="center">Optipus</h1>

<p align="center">
  Un moteur de jeu écrit en Rust, conçu pour faire tourner des jeux 3D exigeants sur des PC modestes.
</p>

<p align="center">
  <a href="https://github.com/EReale29/optipus/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/EReale29/optipus/actions/workflows/ci.yml/badge.svg"></a>
  <a href="#licence"><img alt="Licence : MIT OU Apache-2.0" src="https://img.shields.io/badge/licence-MIT%20OU%20Apache--2.0-blue"></a>
  <img alt="Rust 1.80+" src="https://img.shields.io/badge/rust-1.80%2B-orange?logo=rust">
  <img alt="État : pré-alpha" src="https://img.shields.io/badge/%C3%A9tat-pr%C3%A9--alpha-red">
</p>

<p align="center"><a href="README.md">Read in English</a></p>

---

> [!IMPORTANT]
> **Optipus n'en est qu'au tout début.** Il ne sait pas encore afficher une image. Ce qui existe
> aujourd'hui, c'est son cœur de performance : tri de visibilité, regroupement des appels de
> dessin et cache à budget mémoire, avec une interface C utilisée depuis C++ et C#. Tout le
> reste est prévu, pas construit.

## Vision

La plupart des joueurs n'ont pas le matériel pour lequel les jeux 3D récents sont réglés. Les
moteurs traitent souvent les petits PC comme un préréglage ajouté à la fin. Optipus fait
l'inverse : **le chemin économe est le chemin par défaut**, et chaque système est d'abord
pensé pour faire moins de travail.

Trois principes :

1. **Décider par groupes.** Tester une zone entière du monde une fois, plutôt que chaque objet.
2. **Ne payer que ce que le joueur voit.** Ignorer tout ce qui est hors du champ de la caméra.
3. **Ne jamais recalculer ce qu'on peut garder.** Conserver les résultats en mémoire, dans un budget strict.

## Le problème

Sur un petit PC, c'est souvent le processeur qui limite l'image avant la carte graphique :
décider quoi dessiner et envoyer un appel de dessin par objet coûte plus cher que dessiner.
Une scène avec 10 000 objets visibles, c'est 10 000 tests et 10 000 appels au pilote par image
si rien ne les regroupe. Optipus s'attaque directement à ce coût, et le mesure.

## Ce qui existe aujourd'hui

| Crate | Rôle | État |
| --- | --- | --- |
| `optipus-cull` | Tri par champ de vision et par distance ; grille qui accepte ou rejette des cases entières en un test | Fait, testé |
| `optipus-batch` | Regroupe les objets visibles par maillage et matériau en appels de dessin instanciés | Fait, testé |
| `optipus-cache` | Cache LRU borné par un budget en octets, avec épinglage et statistiques | Fait, testé |
| `optipus-ffi` | Interface C ([`optipus.h`](crates/optipus-ffi/include/optipus.h)) pour la grille | Fait, testé |
| `optipus` | Crate de façade qui réexporte le tout | Fait |

Aucune dépendance externe, et aucun code `unsafe` dans les trois crates du cœur.

### Mesuré, pas promis

`cargo run --release -p optipus --example city` : une ville synthétique de 250 000 objets,
caméra en mouvement sur 120 images. Sur un portable Apple M2 (8 Go), en version optimisée :

```text
objects tested, brute force: 250000
objects tested, loose grid:  4534
cull time, brute force:      1.414 ms/frame
cull time, loose grid:       0.218 ms/frame
draw calls before batching:  9833
draw calls after batching:   192
```

Les nombres d'objets et d'appels sont déterministes ; les temps dépendent de la machine. C'est
une mesure synthétique des étapes de tri et de regroupement, pas d'un jeu.

## Prévu

Rien de ce qui suit n'existe encore. Voir la [feuille de route](ROADMAP.md).

- Un moteur de rendu (sur wgpu : Direct3D 12, Vulkan, Metal) qui utilise ces étapes.
- Tri sur la carte graphique et tri par occlusion.
- Niveaux de détail choisis selon la taille à l'écran.
- Système d'entités, chaîne d'import des ressources, son, entrées, physique.
- Plugins Unreal Engine (C++) et Unity (C#).
- Un éditeur, bien plus tard.

## Installation et démarrage

```toml
[dependencies]
optipus = { git = "https://github.com/EReale29/optipus" }
```

Rust 1.80 ou plus récent. Windows est la cible principale ; Linux et macOS sont aussi compilés
et testés par l'intégration continue. Exemples complets : [guide de démarrage](docs/quick-start.md),
[`examples/cpp`](examples/cpp), [`examples/csharp`](examples/csharp).

## Documentation

La documentation détaillée est en anglais, dans [`docs/`](docs/introduction.md) et
[ARCHITECTURE.md](ARCHITECTURE.md).

## Contribuer

Commence par [CONTRIBUTING.md](CONTRIBUTING.md) (les contributions en français sont bienvenues
dans les issues et les discussions), puis regarde les issues
[`good first issue`](https://github.com/EReale29/optipus/labels/good%20first%20issue).
Chacun respecte le [code de conduite](CODE_OF_CONDUCT.md). Les failles de sécurité se signalent
en privé : [SECURITY.md](SECURITY.md).

## Licence

Au choix : licence Apache 2.0 ([LICENSE-APACHE](LICENSE-APACHE)) ou licence MIT
([LICENSE-MIT](LICENSE-MIT)). Sauf mention contraire, toute contribution proposée est placée
sous ces deux mêmes licences.
