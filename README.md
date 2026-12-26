# Échecs

<p align="center">
  <img src="assets/icon.png" alt="Icône d'Échecs" width="128">
</p>

Application desktop d'échecs écrite en Rust. Jouez contre l'ordinateur ou à deux sur le même écran, avec une interface en français, la notation algébrique française et un moteur local.

Le binaire s'appelle `echecs`.

## Fonctionnalités

- **Deux modes** : contre l'ordinateur, ou deux joueurs en local
- **Trois niveaux** : Facile, Moyen, Difficile
- **Couleur au choix** contre l'ordinateur (Blancs ou Noirs) ; l'échiquier se retourne automatiquement si vous jouez les Noirs
- **Coups légaux uniquement** : sélection, glisser-déposer, roque, prise en passant et promotion
- **Fin de partie** : échec et mat, pat, matériel insuffisant, règle des 50 coups, triple répétition, abandon
- **Historique** en notation française (`Cf3`, `Fb5+`, `Dh4#`, `O-O`, `e8=D`)
- **Pièces capturées** affichées pour chaque camp
- **Annulation** d'un coup (`Ctrl+Z` / `Cmd+Z`)
- **Calcul de l'IA dans un thread séparé**, pour que l'interface reste fluide

## Prérequis

- [Rust](https://rustup.rs/) **1.85** ou plus récent (édition 2024)
- Un compilateur C et les bibliothèques graphiques du système

Sur Debian / Ubuntu :

```bash
sudo apt-get install build-essential pkg-config \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libxkbcommon-dev libssl-dev
```

Sur Fedora :

```bash
sudo dnf install clang clang-devel libxkbcommon-devel pkg-config \
  openssl-devel libxcb-devel gtk3-devel fontconfig-devel
```

Sur macOS et Windows, la chaîne Rust suffit en général.

## Lancer l'application

```bash
git clone https://github.com/houssamtermoussi/chess.git
cd chess
cargo run --release
```

Le binaire de production se trouve ensuite dans `target/release/echecs`.

Pour un lancement de développement :

```bash
cargo run
```

## Utilisation

Au démarrage, une partie **contre l'ordinateur**, niveau **Moyen**, commence avec les Blancs.

Dans le panneau de droite :

| Contrôle | Effet |
| --- | --- |
| **Contre l'ordinateur** / **2 joueurs** | Change de mode et démarre une nouvelle partie |
| **Blancs** / **Noirs** | Choisit votre couleur (mode ordinateur) |
| **Facile** / **Moyen** / **Difficile** | Change le niveau ; le coup en cours n'est pas rejoué |
| **Nouvelle partie** | Relance une partie avec les réglages actuels |
| **Annuler** | Revient en arrière (deux demi-coups contre l'ordinateur, un seul à deux joueurs) |
| **Retourner** | Inverse l'orientation de l'échiquier |
| **Abandonner** | Termine la partie ; le camp au trait abandonne en mode local |

### Jouer un coup

1. Cliquez une pièce, puis une case de destination, **ou** glissez la pièce.
2. Les cases légales sont indiquées par un point, ou par un cercle si la case est occupée.
3. Lors d'une promotion, choisissez Dame, Tour, Fou ou Cavalier.

Le dernier coup est surligné. Le roi en échec est marqué en rouge.

### Raccourcis

| Raccourci | Action |
| --- | --- |
| `Ctrl+Z` / `Cmd+Z` | Annuler le dernier coup |
| `Échap` | Désélectionner la pièce ou annuler une promotion |

## Niveaux de l'ordinateur

Le moteur cherche les coups avec un negamax, un élagage alpha-bêta et une recherche de quiétude sur les captures et les promotions. L'évaluation combine la valeur des pièces et des tables de cases.

| Niveau | Profondeur max. | Temps max. | Comportement |
| --- | --- | --- | --- |
| Facile | 2 | 180 ms | Choisit au hasard parmi les coups proches du meilleur |
| Moyen | 3 | 550 ms | Joue le meilleur coup trouvé |
| Difficile | 4 | 1,4 s | Joue le meilleur coup trouvé, avec une recherche plus profonde |

## Installation Linux (bureau)

Après `cargo build --release` :

```bash
install -Dm755 target/release/echecs ~/.local/bin/echecs
install -Dm644 assets/echecs.desktop ~/.local/share/applications/echecs.desktop
install -Dm644 assets/icons/echecs.png ~/.local/share/icons/hicolor/512x512/apps/echecs.png
```

Les icônes déjà redimensionnées sont dans `assets/icons/hicolor/`. L'entrée de bureau lance `echecs` ; `~/.local/bin` doit être dans le `PATH`.

## Tests

```bash
cargo test
```

Les tests couvrent notamment le mat du berger, l'annulation, la promotion, la conversion SAN française, un coup légal en ouverture et un mat du couloir.

## Structure du projet

```text
chess/
├── assets/           # icône, police DejaVu Sans, fichier .desktop
├── src/
│   ├── main.rs       # fenêtre native (eframe)
│   ├── app.rs        # interface, échiquier, raccourcis
│   ├── game.rs       # état de partie, règles, historique
│   ├── engine.rs     # moteur et niveaux de difficulté
│   └── notation.rs   # SAN anglais → SAN français
├── Cargo.toml
└── README.md
```

Dépendances principales :

- [`eframe`](https://crates.io/crates/eframe) / [`egui`](https://crates.io/crates/egui) pour l'interface
- [`shakmaty`](https://crates.io/crates/shakmaty) pour les règles, les coups légaux et la notation

## Licence

Aucune licence n'est encore indiquée dans le dépôt.
