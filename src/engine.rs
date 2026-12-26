use std::time::{Duration, Instant};

use shakmaty::{Chess, Color, Move, Position, Role, Square};

const MATE: i32 = 30_000;
const INF: i32 = 32_000;

const PAWN_TABLE: [i32; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0, 5, 10, 10, -20, -20, 10, 10, 5, 5, -5, -10, 0, 0, -10, -5, 5, 0, 0, 0,
    20, 20, 0, 0, 0, 5, 5, 10, 25, 25, 10, 5, 5, 10, 10, 20, 30, 30, 20, 10, 10, 50, 50, 50, 50, 50,
    50, 50, 50, 0, 0, 0, 0, 0, 0, 0, 0,
];

const KNIGHT_TABLE: [i32; 64] = [
    -50, -40, -30, -30, -30, -30, -40, -50, -40, -20, 0, 5, 5, 0, -20, -40, -30, 5, 10, 15, 15, 10,
    5, -30, -30, 0, 15, 20, 20, 15, 0, -30, -30, 5, 15, 20, 20, 15, 5, -30, -30, 0, 10, 15, 15, 10,
    0, -30, -40, -20, 0, 0, 0, 0, -20, -40, -50, -40, -30, -30, -30, -30, -40, -50,
];

const BISHOP_TABLE: [i32; 64] = [
    -20, -10, -10, -10, -10, -10, -10, -20, -10, 5, 0, 0, 0, 0, 5, -10, -10, 10, 10, 10, 10, 10, 10,
    -10, -10, 0, 10, 10, 10, 10, 0, -10, -10, 5, 5, 10, 10, 5, 5, -10, -10, 0, 5, 10, 10, 5, 0, -10,
    -10, 0, 0, 0, 0, 0, 0, -10, -20, -10, -10, -10, -10, -10, -10, -20,
];

const ROOK_TABLE: [i32; 64] = [
    0, 0, 0, 5, 5, 0, 0, 0, -5, 0, 0, 0, 0, 0, 0, -5, -5, 0, 0, 0, 0, 0, 0, -5, -5, 0, 0, 0, 0, 0, 0,
    -5, -5, 0, 0, 0, 0, 0, 0, -5, -5, 0, 0, 0, 0, 0, 0, -5, 5, 10, 10, 10, 10, 10, 10, 5, 0, 0, 0, 0,
    0, 0, 0, 0,
];

const QUEEN_TABLE: [i32; 64] = [
    -20, -10, -10, -5, -5, -10, -10, -20, -10, 0, 5, 0, 0, 0, 0, -10, -10, 5, 5, 5, 5, 5, 0, -10, 0,
    0, 5, 5, 5, 5, 0, -5, -5, 0, 5, 5, 5, 5, 0, -5, -10, 0, 5, 5, 5, 5, 0, -10, -10, 0, 0, 0, 0, 0,
    0, -10, -20, -10, -10, -5, -5, -10, -10, -20,
];

const KING_TABLE: [i32; 64] = [
    20, 30, 10, 0, 0, 10, 30, 20, 20, 20, 0, 0, 0, 0, 20, 20, -10, -20, -20, -20, -20, -20, -20, -10,
    -20, -30, -30, -40, -40, -30, -30, -20, -30, -40, -40, -50, -50, -40, -40, -30, -30, -40, -40,
    -50, -50, -40, -40, -30, -30, -40, -40, -50, -50, -40, -40, -30, -30, -40, -40, -50, -50, -40,
    -40, -30,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub fn label(self) -> &'static str {
        match self {
            Self::Easy => "Facile",
            Self::Medium => "Moyen",
            Self::Hard => "Difficile",
        }
    }

    fn max_depth(self) -> i32 {
        match self {
            Self::Easy => 2,
            Self::Medium => 3,
            Self::Hard => 4,
        }
    }

    fn time_limit(self) -> Duration {
        match self {
            Self::Easy => Duration::from_millis(180),
            Self::Medium => Duration::from_millis(550),
            Self::Hard => Duration::from_millis(1400),
        }
    }
}

pub fn choose_move(pos: &Chess, difficulty: Difficulty) -> Option<Move> {
    let mut search = Search::new(difficulty.time_limit());
    let scored = search.search_root(pos, difficulty.max_depth());
    if scored.is_empty() {
        return pos.legal_moves().into_iter().next();
    }

    if difficulty == Difficulty::Easy {
        let best = scored[0].1;
        let pool: Vec<Move> = scored
            .iter()
            .filter(|(_, score)| *score >= best - 90)
            .map(|(mv, _)| *mv)
            .collect();
        let idx = (rng() as usize) % pool.len();
        return Some(pool[idx]);
    }

    Some(scored[0].0)
}

struct Search {
    deadline: Instant,
    nodes: u64,
    stop: bool,
}

impl Search {
    fn new(limit: Duration) -> Self {
        Self {
            deadline: Instant::now() + limit,
            nodes: 0,
            stop: false,
        }
    }

    fn time_up(&mut self) -> bool {
        if self.stop {
            return true;
        }
        self.nodes += 1;
        if self.nodes.is_multiple_of(2048) && Instant::now() >= self.deadline {
            self.stop = true;
        }
        self.stop
    }

    fn search_root(&mut self, pos: &Chess, max_depth: i32) -> Vec<(Move, i32)> {
        let mut moves = ordered_moves(pos);
        if moves.is_empty() {
            return Vec::new();
        }

        let mut best_scored: Vec<(Move, i32)> = moves.iter().copied().map(|mv| (mv, 0)).collect();

        for depth in 1..=max_depth {
            let mut scored = Vec::with_capacity(moves.len());
            let mut alpha = -INF;
            let beta = INF;
            let mut completed = true;

            for mv in &moves {
                if self.time_up() {
                    completed = false;
                    break;
                }
                let mut next = pos.clone();
                next.play_unchecked(*mv);
                let score = -self.negamax(&next, depth - 1, -beta, -alpha, 1);
                scored.push((*mv, score));
                if score > alpha {
                    alpha = score;
                }
            }

            if !completed || scored.len() != moves.len() {
                break;
            }

            scored.sort_by_key(|a| std::cmp::Reverse(a.1));
            moves = scored.iter().map(|(mv, _)| *mv).collect();
            best_scored = scored;

            if best_scored[0].1.abs() > MATE - 100 {
                break;
            }
        }

        best_scored
    }

    fn negamax(&mut self, pos: &Chess, depth: i32, mut alpha: i32, beta: i32, ply: i32) -> i32 {
        if self.time_up() {
            return evaluate(pos);
        }
        if pos.is_checkmate() {
            return -MATE + ply;
        }
        if pos.is_game_over() || pos.halfmoves() >= 100 {
            return 0;
        }
        if depth <= 0 {
            return self.quiescence(pos, alpha, beta, ply);
        }

        let mut best = -INF;
        for mv in ordered_moves(pos) {
            let mut next = pos.clone();
            next.play_unchecked(mv);
            let score = -self.negamax(&next, depth - 1, -beta, -alpha, ply + 1);
            if score > best {
                best = score;
            }
            if score > alpha {
                alpha = score;
            }
            if alpha >= beta {
                break;
            }
        }
        best
    }

    fn quiescence(&mut self, pos: &Chess, mut alpha: i32, beta: i32, ply: i32) -> i32 {
        if self.time_up() {
            return evaluate(pos);
        }
        if pos.is_checkmate() {
            return -MATE + ply;
        }
        if pos.is_game_over() {
            return 0;
        }

        let stand = evaluate(pos);
        if stand >= beta {
            return beta;
        }
        if stand > alpha {
            alpha = stand;
        }

        let mut captures: Vec<Move> = pos
            .legal_moves()
            .into_iter()
            .filter(|mv| mv.is_capture() || mv.is_promotion())
            .collect();
        captures.sort_by_key(|mv| -move_order_score(*mv));

        for mv in captures {
            let mut next = pos.clone();
            next.play_unchecked(mv);
            let score = -self.quiescence(&next, -beta, -alpha, ply + 1);
            if score >= beta {
                return beta;
            }
            if score > alpha {
                alpha = score;
            }
        }
        alpha
    }
}

fn ordered_moves(pos: &Chess) -> Vec<Move> {
    let mut moves: Vec<Move> = pos.legal_moves().into_iter().collect();
    moves.sort_by_key(|mv| -move_order_score(*mv));
    moves
}

fn move_order_score(mv: Move) -> i32 {
    let mut score = 0;
    if let Some(captured) = mv.capture() {
        score += 10_000 + piece_value(captured) * 10 - piece_value(mv.role());
    }
    if let Some(promo) = mv.promotion() {
        score += 8_000 + piece_value(promo);
    }
    if mv.is_castle() {
        score += 50;
    }
    score
}

fn evaluate(pos: &Chess) -> i32 {
    let mut score = 0;
    for i in 0..64 {
        let square = Square::new(i);
        if let Some(piece) = pos.board().piece_at(square) {
            let value = piece_value(piece.role) + pst(piece.role, square, piece.color);
            if piece.color == Color::White {
                score += value;
            } else {
                score -= value;
            }
        }
    }
    if pos.turn() == Color::White {
        score
    } else {
        -score
    }
}

fn piece_value(role: Role) -> i32 {
    match role {
        Role::Pawn => 100,
        Role::Knight => 320,
        Role::Bishop => 330,
        Role::Rook => 500,
        Role::Queen => 900,
        Role::King => 20_000,
    }
}

fn pst(role: Role, square: Square, color: Color) -> i32 {
    let idx = if color == Color::White {
        u8::from(square) as usize
    } else {
        (u8::from(square) ^ 56) as usize
    };
    match role {
        Role::Pawn => PAWN_TABLE[idx],
        Role::Knight => KNIGHT_TABLE[idx],
        Role::Bishop => BISHOP_TABLE[idx],
        Role::Rook => ROOK_TABLE[idx],
        Role::Queen => QUEEN_TABLE[idx],
        Role::King => KING_TABLE[idx],
    }
}

fn rng() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static STATE: AtomicU64 = AtomicU64::new(0x9E37_79B9_7F4A_7C15);
    let mut x = STATE.load(Ordering::Relaxed);
    if x == 0 {
        x = 0x9E37_79B9_7F4A_7C15;
    }
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    STATE.store(x, Ordering::Relaxed);
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use shakmaty::fen::Fen;
    use shakmaty::{CastlingMode, Position};

    fn from_fen(fen: &str) -> Chess {
        let parsed: Fen = fen.parse().expect("fen");
        parsed
            .into_position(CastlingMode::Standard)
            .expect("position")
    }

    #[test]
    fn chooses_a_legal_opening_move() {
        let pos = Chess::default();
        let mv = choose_move(&pos, Difficulty::Easy).expect("move");
        assert!(pos.is_legal(mv));
    }

    #[test]
    fn finds_back_rank_mate() {
        let pos = from_fen("6k1/5ppp/8/8/8/8/5PPP/4R1K1 w - - 0 1");
        let mv = choose_move(&pos, Difficulty::Hard).expect("move");
        let mut next = pos.clone();
        next.play_unchecked(mv);
        assert!(next.is_checkmate(), "expected mate, got {mv}");
    }
}
