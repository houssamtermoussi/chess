use shakmaty::{
    Chess, Color, EnPassantMode, KnownOutcome, Move, Outcome, Piece, Position, Role, Square,
    san::SanPlus,
    zobrist::Zobrist64,
};

use crate::engine::Difficulty;
use crate::notation::french_san;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMode {
    Local,
    VsComputer,
}

#[derive(Clone, Debug)]
pub struct HistoryEntry {
    pub mv: Move,
    pub san_fr: String,
    pub captured: Option<Piece>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameEnd {
    Checkmate { winner: Color },
    Stalemate,
    InsufficientMaterial,
    FiftyMoves,
    Threefold,
    Resignation { winner: Color },
}

pub struct Game {
    pub position: Chess,
    pub history: Vec<HistoryEntry>,
    hashes: Vec<u64>,
    pub mode: GameMode,
    pub player_color: Color,
    pub difficulty: Difficulty,
    pub flipped: bool,
    pub selected: Option<Square>,
    pub pending_promotion: Option<(Square, Square)>,
    pub last_move: Option<(Square, Square)>,
    pub resigned: Option<Color>,
}

impl Game {
    pub fn new(mode: GameMode, player_color: Color, difficulty: Difficulty) -> Self {
        let position = Chess::default();
        let hash = position_hash(&position);
        Self {
            position,
            history: Vec::new(),
            hashes: vec![hash],
            mode,
            player_color,
            difficulty,
            flipped: mode == GameMode::VsComputer && player_color == Color::Black,
            selected: None,
            pending_promotion: None,
            last_move: None,
            resigned: None,
        }
    }

    pub fn restart(&mut self) {
        *self = Self::new(self.mode, self.player_color, self.difficulty);
    }

    pub fn is_over(&self) -> bool {
        self.end().is_some()
    }

    pub fn is_human_turn(&self) -> bool {
        if self.is_over() || self.pending_promotion.is_some() {
            return false;
        }
        match self.mode {
            GameMode::Local => true,
            GameMode::VsComputer => self.position.turn() == self.player_color,
        }
    }

    pub fn is_ai_turn(&self) -> bool {
        self.mode == GameMode::VsComputer
            && !self.is_over()
            && self.pending_promotion.is_none()
            && self.position.turn() != self.player_color
    }

    pub fn click_square(&mut self, square: Square) -> bool {
        if !self.is_human_turn() {
            return false;
        }

        if let Some(from) = self.selected {
            if from == square {
                self.selected = None;
                return false;
            }
            if self.try_move(from, square) {
                return true;
            }
        }

        if let Some(piece) = self.position.board().piece_at(square)
            && piece.color == self.position.turn()
        {
            self.selected = Some(square);
        } else {
            self.selected = None;
        }
        false
    }

    pub fn drop_piece(&mut self, from: Square, to: Square) -> bool {
        if !self.is_human_turn() {
            return false;
        }
        self.selected = Some(from);
        self.try_move(from, to)
    }

    pub fn finish_promotion(&mut self, role: Role) -> bool {
        let Some((from, to)) = self.pending_promotion.take() else {
            return false;
        };
        if let Some(mv) = self.find_move(from, to, Some(role)) {
            self.play(mv);
            true
        } else {
            false
        }
    }

    pub fn cancel_promotion(&mut self) {
        self.pending_promotion = None;
        self.selected = None;
    }

    pub fn apply_move(&mut self, mv: Move) {
        if self.position.is_legal(mv) {
            self.play(mv);
        }
    }

    pub fn undo(&mut self) {
        if self.history.is_empty() {
            return;
        }
        self.resigned = None;
        self.pending_promotion = None;
        self.selected = None;

        let steps = if self.mode == GameMode::VsComputer && self.history.len() >= 2 {
            if self.position.turn() == self.player_color {
                2
            } else {
                1
            }
        } else {
            1
        };

        for _ in 0..steps {
            if self.history.pop().is_none() {
                break;
            }
            self.hashes.pop();
        }
        self.rebuild_position();
    }

    pub fn resign(&mut self) {
        if self.is_over() {
            return;
        }
        let loser = match self.mode {
            GameMode::Local => self.position.turn(),
            GameMode::VsComputer => self.player_color,
        };
        self.resigned = Some(loser);
        self.selected = None;
        self.pending_promotion = None;
    }

    pub fn legal_targets(&self) -> Vec<Square> {
        let Some(from) = self.selected else {
            return Vec::new();
        };
        let mut targets = Vec::new();
        for mv in self.position.legal_moves() {
            if move_from(mv) == Some(from) {
                let dest = move_dest(mv);
                if !targets.contains(&dest) {
                    targets.push(dest);
                }
            }
        }
        targets
    }

    pub fn end(&self) -> Option<GameEnd> {
        if let Some(loser) = self.resigned {
            return Some(GameEnd::Resignation {
                winner: loser.other(),
            });
        }
        match self.position.outcome() {
            Outcome::Known(KnownOutcome::Decisive { winner }) => {
                Some(GameEnd::Checkmate { winner })
            }
            Outcome::Known(KnownOutcome::Draw) => {
                if self.position.is_stalemate() {
                    Some(GameEnd::Stalemate)
                } else {
                    Some(GameEnd::InsufficientMaterial)
                }
            }
            Outcome::Unknown => {
                if self.position.halfmoves() >= 100 {
                    Some(GameEnd::FiftyMoves)
                } else if self.is_threefold() {
                    Some(GameEnd::Threefold)
                } else {
                    None
                }
            }
        }
    }

    pub fn status_text(&self, thinking: bool) -> String {
        if thinking {
            return "L'ordinateur réfléchit…".to_owned();
        }
        if let Some(end) = self.end() {
            return match end {
                GameEnd::Checkmate { winner } => {
                    format!("Échec et mat — les {} gagnent", color_name(winner))
                }
                GameEnd::Stalemate => "Pat — partie nulle".to_owned(),
                GameEnd::InsufficientMaterial => {
                    "Matériel insuffisant — partie nulle".to_owned()
                }
                GameEnd::FiftyMoves => "Règle des 50 coups — partie nulle".to_owned(),
                GameEnd::Threefold => "Triple répétition — partie nulle".to_owned(),
                GameEnd::Resignation { winner } => {
                    format!("Abandon — les {} gagnent", color_name(winner))
                }
            };
        }

        let side = color_name(self.position.turn());
        if self.position.is_check() {
            format!("Échec au roi {side} — trait aux {side}")
        } else {
            format!("Trait aux {side}")
        }
    }

    pub fn captured_by(&self, capturer: Color) -> Vec<Role> {
        let mut remaining = [0u8; 6];
        for square in all_squares() {
            if let Some(piece) = self.position.board().piece_at(square)
                && piece.color != capturer
            {
                remaining[role_index(piece.role)] += 1;
            }
        }
        let start = [8, 2, 2, 2, 1, 1];
        let mut captured = Vec::new();
        for (idx, start_count) in start.iter().enumerate() {
            let missing = start_count.saturating_sub(remaining[idx]);
            for _ in 0..missing {
                captured.push(role_from_index(idx));
            }
        }
        captured
    }

    fn try_move(&mut self, from: Square, to: Square) -> bool {
        let promotions: Vec<Move> = self
            .position
            .legal_moves()
            .into_iter()
            .filter(|mv| move_from(*mv) == Some(from) && move_dest(*mv) == to && mv.is_promotion())
            .collect();
        if promotions.len() > 1 {
            self.pending_promotion = Some((from, to));
            self.selected = Some(from);
            return false;
        }
        if let Some(mv) = self.find_move(from, to, promotions.first().and_then(|mv| mv.promotion()))
        {
            self.play(mv);
            true
        } else {
            false
        }
    }

    fn find_move(&self, from: Square, to: Square, promotion: Option<Role>) -> Option<Move> {
        self.position.legal_moves().into_iter().find(|mv| {
            move_from(*mv) == Some(from)
                && move_dest(*mv) == to
                && mv.promotion() == promotion
        })
    }

    fn play(&mut self, mv: Move) {
        let captured = captured_piece(&self.position, mv);
        let san = french_san(&SanPlus::from_move(self.position.clone(), mv).to_string());
        let from = move_from(mv).unwrap_or(mv.to());
        let to = move_dest(mv);
        self.position.play_unchecked(mv);
        self.history.push(HistoryEntry {
            mv,
            san_fr: san,
            captured,
        });
        self.hashes.push(position_hash(&self.position));
        self.last_move = Some((from, to));
        self.selected = None;
        self.pending_promotion = None;
    }

    fn rebuild_position(&mut self) {
        self.position = Chess::default();
        for entry in &self.history {
            self.position.play_unchecked(entry.mv);
        }
        self.last_move = self.history.last().map(|entry| {
            (
                move_from(entry.mv).unwrap_or(entry.mv.to()),
                move_dest(entry.mv),
            )
        });
    }

    fn is_threefold(&self) -> bool {
        let Some(current) = self.hashes.last() else {
            return false;
        };
        self.hashes.iter().filter(|hash| *hash == current).count() >= 3
    }
}

pub fn color_name(color: Color) -> &'static str {
    match color {
        Color::White => "Blancs",
        Color::Black => "Noirs",
    }
}

pub fn move_from(mv: Move) -> Option<Square> {
    match mv {
        Move::Castle { king, .. } => Some(king),
        _ => mv.from(),
    }
}

pub fn move_dest(mv: Move) -> Square {
    match mv {
        Move::Castle { king, rook } => {
            let rank = king.rank();
            if rook.file() > king.file() {
                Square::from_coords(shakmaty::File::G, rank)
            } else {
                Square::from_coords(shakmaty::File::C, rank)
            }
        }
        _ => mv.to(),
    }
}

fn captured_piece(pos: &Chess, mv: Move) -> Option<Piece> {
    if mv.is_en_passant() {
        let from = mv.from()?;
        let captured_square = Square::from_coords(mv.to().file(), from.rank());
        pos.board().piece_at(captured_square)
    } else {
        mv.capture()
            .and_then(|role| pos.board().piece_at(mv.to()).map(|piece| Piece { color: piece.color, role }))
            .or_else(|| {
                mv.capture().map(|role| Piece {
                    color: pos.turn().other(),
                    role,
                })
            })
    }
}

fn position_hash(pos: &Chess) -> u64 {
    pos.zobrist_hash::<Zobrist64>(EnPassantMode::Legal).0
}

fn all_squares() -> impl Iterator<Item = Square> {
    (0..64).map(Square::new)
}

fn role_index(role: Role) -> usize {
    match role {
        Role::Pawn => 0,
        Role::Knight => 1,
        Role::Bishop => 2,
        Role::Rook => 3,
        Role::Queen => 4,
        Role::King => 5,
    }
}

fn role_from_index(idx: usize) -> Role {
    match idx {
        0 => Role::Pawn,
        1 => Role::Knight,
        2 => Role::Bishop,
        3 => Role::Rook,
        4 => Role::Queen,
        _ => Role::King,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shakmaty::Role;

    fn play_uci(game: &mut Game, uci: &str) {
        let parsed: shakmaty::uci::UciMove = uci.parse().unwrap();
        let mv = parsed.to_move(&game.position).unwrap();
        game.apply_move(mv);
    }

    #[test]
    fn fools_mate_ends_game() {
        let mut game = Game::new(GameMode::Local, Color::White, Difficulty::Easy);
        play_uci(&mut game, "f2f3");
        play_uci(&mut game, "e7e5");
        play_uci(&mut game, "g2g4");
        play_uci(&mut game, "d8h4");
        assert_eq!(
            game.end(),
            Some(GameEnd::Checkmate {
                winner: Color::Black
            })
        );
        assert_eq!(game.history.last().unwrap().san_fr, "Dh4#");
    }

    #[test]
    fn undo_restores_start() {
        let mut game = Game::new(GameMode::Local, Color::White, Difficulty::Easy);
        play_uci(&mut game, "e2e4");
        game.undo();
        assert_eq!(game.position, Chess::default());
        assert!(game.history.is_empty());
    }

    #[test]
    fn promotion_requires_choice() {
        let mut game = Game::new(GameMode::Local, Color::White, Difficulty::Easy);
        game.position = "8/P7/8/8/8/8/8/k6K w - - 0 1"
            .parse::<shakmaty::fen::Fen>()
            .unwrap()
            .into_position(shakmaty::CastlingMode::Standard)
            .unwrap();
        game.hashes = vec![position_hash(&game.position)];
        assert!(!game.drop_piece(Square::A7, Square::A8));
        assert_eq!(game.pending_promotion, Some((Square::A7, Square::A8)));
        assert!(game.finish_promotion(Role::Queen));
        assert_eq!(
            game.position.board().piece_at(Square::A8).unwrap().role,
            Role::Queen
        );
    }
}
