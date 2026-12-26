# Chess

<p align="center">
  <img src="assets/icon.png" alt="Chess icon" width="128">
</p>

Desktop chess application written in Rust. Play against the computer or locally with two players on the same screen, with standard algebraic notation and a built-in engine.

The binary is named `chess`.

## Features

- **Two modes**: vs Computer or local 2 Players
- **Three difficulty levels**: Easy, Medium, Hard
- **Color selection** against the computer (White or Black); the board automatically flips when playing as Black
- **Legal moves only**: click-to-move, drag-and-drop, castling, en passant, and promotion
- **Game endings**: checkmate, stalemate, insufficient material, 50-move rule, threefold repetition, and resignation
- **Move history** in standard algebraic notation (`Nf3`, `Bb5+`, `Qh4#`, `O-O`, `e8=Q`)
- **Captured pieces** displayed for each side
- **Undo move** (`Ctrl+Z` / `Cmd+Z`)
- **Background AI thread**, keeping the interface responsive while the engine thinks

## Prerequisites

- [Rust](https://rustup.rs/) **1.85** or newer (2024 edition)
- A C compiler and system graphics libraries

On Debian / Ubuntu:

```bash
sudo apt-get install build-essential pkg-config \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libxkbcommon-dev libssl-dev
```

On Fedora:

```bash
sudo dnf install clang clang-devel libxkbcommon-devel pkg-config \
  openssl-devel libxcb-devel gtk3-devel fontconfig-devel
```

On macOS and Windows, the standard Rust toolchain is generally sufficient.

## Running the App

```bash
git clone https://github.com/houssamtermoussi/chess.git
cd chess
cargo run --release
```

The release binary is built at `target/release/chess`.

For a debug build:

```bash
cargo run
```

## Usage

At startup, a **vs Computer** game begins on **Medium** difficulty, playing as **White**.

In the right-hand panel:

| Control | Effect |
| --- | --- |
| **vs Computer** / **2 Players** | Switch mode and start a new game |
| **White** / **Black** | Choose your color (vs Computer mode) |
| **Easy** / **Medium** / **Hard** | Change difficulty; the current move is not replayed |
| **New Game** | Restart a game with the current settings |
| **Undo** | Take back a move (two plies vs Computer, one ply in 2 Players) |
| **Flip Board** | Reverse the board orientation |
| **Resign** | End the game; the side to move resigns in local mode |

### Making a Move

1. Click a piece, then click a destination square, **or** drag and drop the piece.
2. Legal destination squares are marked with a dot, or a ring when occupied.
3. On pawn promotion, choose Queen, Rook, Bishop, or Knight.

The last move is highlighted, and a king in check is marked in red.

### Shortcuts

| Shortcut | Action |
| --- | --- |
| `Ctrl+Z` / `Cmd+Z` | Undo the last move |
| `Esc` | Deselect piece or cancel promotion |

## Computer Difficulty Levels

The engine searches moves using negamax with alpha-beta pruning and quiescence search on captures and promotions. Evaluation combines material values and piece-square tables.

| Level | Max Depth | Max Time | Behavior |
| --- | --- | --- | --- |
| Easy | 2 | 180 ms | Picks randomly among moves close to the best |
| Medium | 3 | 550 ms | Plays the best move found |
| Hard | 4 | 1.4 s | Plays the best move found with a deeper search |

## Linux Desktop Installation

After running `cargo build --release`:

```bash
install -Dm755 target/release/chess ~/.local/bin/chess
install -Dm644 assets/chess.desktop ~/.local/share/applications/chess.desktop
install -Dm644 assets/icons/chess.png ~/.local/share/icons/hicolor/512x512/apps/chess.png
```

Pre-sized icons are available in `assets/icons/hicolor/`. The desktop entry runs `chess`; make sure `~/.local/bin` is in your `PATH`.

## Tests

```bash
cargo test
```

Tests cover fool's mate, undo, pawn promotion, legal opening moves, and back-rank checkmate.

## Project Structure

```text
chess/
├── assets/           # app icon, DejaVu Sans font, .desktop file
├── src/
│   ├── main.rs       # native window (eframe)
│   ├── app.rs        # UI, board rendering, shortcuts
│   ├── game.rs       # game state, rules, move history
│   └── engine.rs     # search engine and difficulty levels
├── Cargo.toml
└── README.md
```

Main dependencies:

- [`eframe`](https://crates.io/crates/eframe) / [`egui`](https://crates.io/crates/egui) for the UI
- [`shakmaty`](https://crates.io/crates/shakmaty) for chess rules, legal move generation, and SAN notation

## License

No license has been specified in this repository yet.
