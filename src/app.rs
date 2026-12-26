use std::sync::mpsc::{self, Receiver};
use std::thread;

use eframe::egui::{
    self, Align2, Color32, FontData, FontDefinitions, FontFamily, FontId, Frame, Pos2, Rect, Sense,
    Stroke, Vec2, Visuals,
};
use shakmaty::{Color, Piece, Position, Role, Square};

use crate::engine::{self, Difficulty};
use crate::game::{self, Game, GameMode};

const LIGHT: Color32 = Color32::from_rgb(240, 217, 181);
const DARK: Color32 = Color32::from_rgb(181, 136, 99);
const SELECTED: Color32 = Color32::from_rgb(246, 246, 105);
const LAST_MOVE: Color32 = Color32::from_rgb(205, 210, 106);
const CHECK: Color32 = Color32::from_rgb(220, 80, 70);
const PANEL: Color32 = Color32::from_rgb(28, 32, 38);
const BG: Color32 = Color32::from_rgb(20, 23, 28);

pub struct ChessApp {
    game: Game,
    thinking: bool,
    ai_generation: u64,
    ai_rx: Option<Receiver<(u64, Option<shakmaty::Move>)>>,
    drag_from: Option<Square>,
}

impl ChessApp {
    pub fn new() -> Self {
        Self {
            game: Game::new(GameMode::VsComputer, Color::White, Difficulty::Medium),
            thinking: false,
            ai_generation: 0,
            ai_rx: None,
            drag_from: None,
        }
    }

    fn start_new_game(&mut self, mode: GameMode, color: Color, difficulty: Difficulty) {
        self.ai_generation = self.ai_generation.wrapping_add(1);
        self.thinking = false;
        self.ai_rx = None;
        self.drag_from = None;
        self.game = Game::new(mode, color, difficulty);
    }

    fn maybe_start_ai(&mut self, ctx: &egui::Context) {
        if !self.game.is_ai_turn() || self.thinking {
            return;
        }
        self.thinking = true;
        self.ai_generation = self.ai_generation.wrapping_add(1);
        let generation = self.ai_generation;
        let position = self.game.position.clone();
        let difficulty = self.game.difficulty;
        let (tx, rx) = mpsc::channel();
        self.ai_rx = Some(rx);
        let ctx = ctx.clone();
        thread::spawn(move || {
            let mv = engine::choose_move(&position, difficulty);
            let _ = tx.send((generation, mv));
            ctx.request_repaint();
        });
    }

    fn poll_ai(&mut self) {
        let Some(rx) = &self.ai_rx else {
            return;
        };
        match rx.try_recv() {
            Ok((generation, mv)) => {
                self.ai_rx = None;
                self.thinking = false;
                if generation == self.ai_generation
                    && let Some(mv) = mv
                {
                    self.game.apply_move(mv);
                }
            }
            Err(mpsc::TryRecvError::Empty) => {}
            Err(mpsc::TryRecvError::Disconnected) => {
                self.ai_rx = None;
                self.thinking = false;
            }
        }
    }
}

impl eframe::App for ChessApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_ai();
        self.maybe_start_ai(ctx);
        if self.thinking {
            ctx.request_repaint();
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.handle_shortcuts(ui);

        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Échecs");
                ui.separator();
                ui.label(self.game.status_text(self.thinking));
            });
        });

        egui::Panel::right("side")
            .default_size(280.0)
            .min_size(240.0)
            .frame(Frame::new().fill(PANEL).inner_margin(12.0))
            .show(ui, |ui| {
                self.side_panel(ui);
            });

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(16.0))
            .show(ui, |ui| {
                self.board_panel(ui);
            });

        self.promotion_dialog(ui);
    }
}

impl ChessApp {
    fn handle_shortcuts(&mut self, ui: &egui::Ui) {
        let undo = ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Z));
        let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if undo && !self.thinking {
            self.game.undo();
        }
        if escape {
            self.game.selected = None;
            self.game.cancel_promotion();
            self.drag_from = None;
        }
    }

    fn side_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Partie");
        ui.add_space(8.0);

        ui.label("Mode");
        ui.horizontal(|ui| {
            if ui
                .selectable_label(self.game.mode == GameMode::VsComputer, "Contre l'ordinateur")
                .clicked()
                && self.game.mode != GameMode::VsComputer
            {
                self.start_new_game(GameMode::VsComputer, self.game.player_color, self.game.difficulty);
            }
            if ui
                .selectable_label(self.game.mode == GameMode::Local, "2 joueurs")
                .clicked()
                && self.game.mode != GameMode::Local
            {
                self.start_new_game(GameMode::Local, Color::White, self.game.difficulty);
            }
        });

        if self.game.mode == GameMode::VsComputer {
            ui.add_space(8.0);
            ui.label("Vous jouez");
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(self.game.player_color == Color::White, "Blancs")
                    .clicked()
                    && self.game.player_color != Color::White
                {
                    self.start_new_game(GameMode::VsComputer, Color::White, self.game.difficulty);
                }
                if ui
                    .selectable_label(self.game.player_color == Color::Black, "Noirs")
                    .clicked()
                    && self.game.player_color != Color::Black
                {
                    self.start_new_game(GameMode::VsComputer, Color::Black, self.game.difficulty);
                }
            });

            ui.add_space(8.0);
            ui.label("Difficulté");
            ui.horizontal(|ui| {
                for difficulty in [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard] {
                    if ui
                        .selectable_label(self.game.difficulty == difficulty, difficulty.label())
                        .clicked()
                    {
                        self.game.difficulty = difficulty;
                    }
                }
            });
        }

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if ui.button("Nouvelle partie").clicked() {
                self.start_new_game(self.game.mode, self.game.player_color, self.game.difficulty);
            }
            if ui
                .add_enabled(!self.game.history.is_empty() && !self.thinking, egui::Button::new("Annuler"))
                .clicked()
            {
                self.game.undo();
            }
        });
        ui.horizontal(|ui| {
            if ui.button("Retourner").clicked() {
                self.game.flipped = !self.game.flipped;
            }
            if ui
                .add_enabled(!self.game.is_over(), egui::Button::new("Abandonner"))
                .clicked()
            {
                self.game.resign();
            }
        });

        ui.add_space(12.0);
        ui.separator();
        ui.label("Pièces prises");
        ui.horizontal_wrapped(|ui| {
            paint_captured(ui, Color::White, &self.game.captured_by(Color::White));
        });
        ui.horizontal_wrapped(|ui| {
            paint_captured(ui, Color::Black, &self.game.captured_by(Color::Black));
        });

        ui.add_space(8.0);
        ui.separator();
        ui.label("Coups");
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                for (idx, entry) in self.game.history.iter().enumerate() {
                    if idx % 2 == 0 {
                        ui.horizontal(|ui| {
                            ui.monospace(format!("{:>2}.", idx / 2 + 1));
                            ui.label(&entry.san_fr);
                            if let Some(black) = self.game.history.get(idx + 1) {
                                ui.label(&black.san_fr);
                            }
                        });
                    }
                }
            });
    }

    fn board_panel(&mut self, ui: &mut egui::Ui) {
        let avail = ui.available_size();
        let board_px = avail.x.min(avail.y).max(320.0);
        let pad_x = ((avail.x - board_px) * 0.5).max(0.0);
        let pad_y = ((avail.y - board_px) * 0.5).max(0.0);
        ui.horizontal(|ui| {
            ui.add_space(pad_x);
            ui.vertical(|ui| {
                ui.add_space(pad_y);
                self.draw_board(ui, board_px);
            });
        });
    }

    fn draw_board(&mut self, ui: &mut egui::Ui, board_px: f32) {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(board_px), Sense::click_and_drag());
        let square = board_px / 8.0;
        let painter = ui.painter_at(rect);
        let flipped = self.game.flipped;
        let legal = self.game.legal_targets();
        let hover = response
            .hover_pos()
            .and_then(|pos| square_at(rect, square, pos, flipped));

        for rank_idx in 0..8 {
            for file_idx in 0..8 {
                let sq = square_from_view(file_idx, rank_idx, flipped);
                let sq_rect = square_rect(rect, square, file_idx, rank_idx);
                let mut fill = if sq.is_light() { LIGHT } else { DARK };
                if self.game.last_move.is_some_and(|(from, to)| sq == from || sq == to) {
                    fill = LAST_MOVE;
                }
                if self.game.selected == Some(sq) {
                    fill = SELECTED;
                }
                painter.rect_filled(sq_rect, 0.0, fill);

                if self.game.position.is_check()
                    && self.game.position.board().king_of(self.game.position.turn()) == Some(sq)
                {
                    painter.rect_filled(sq_rect, 0.0, CHECK.gamma_multiply(0.55));
                }

                if legal.contains(&sq) {
                    let occupied = self.game.position.board().piece_at(sq).is_some()
                        || self.game.position.legal_moves().iter().any(|mv| {
                            game::move_dest(*mv) == sq && mv.is_en_passant()
                        });
                    if occupied {
                        painter.circle_stroke(
                            sq_rect.center(),
                            square * 0.42,
                            Stroke::new(4.0, Color32::from_black_alpha(70)),
                        );
                    } else {
                        painter.circle_filled(
                            sq_rect.center(),
                            square * 0.14,
                            Color32::from_black_alpha(70),
                        );
                    }
                }

                if hover == Some(sq) {
                    painter.rect_stroke(
                        sq_rect,
                        0.0,
                        Stroke::new(2.0, Color32::from_white_alpha(90)),
                        egui::StrokeKind::Inside,
                    );
                }

                let hide_dragged = self.drag_from == Some(sq);
                if !hide_dragged && let Some(piece) = self.game.position.board().piece_at(sq) {
                    paint_piece(&painter, sq_rect.center(), square, piece);
                }

                if file_idx == 0 {
                    let rank_char = if flipped {
                        (b'1' + rank_idx as u8) as char
                    } else {
                        (b'8' - rank_idx as u8) as char
                    };
                    painter.text(
                        sq_rect.left_top() + Vec2::new(3.0, 2.0),
                        Align2::LEFT_TOP,
                        rank_char,
                        FontId::proportional(12.0),
                        coord_color(sq),
                    );
                }
                if rank_idx == 7 {
                    let file_char = if flipped {
                        (b'h' - file_idx as u8) as char
                    } else {
                        (b'a' + file_idx as u8) as char
                    };
                    painter.text(
                        sq_rect.right_bottom() + Vec2::new(-3.0, -2.0),
                        Align2::RIGHT_BOTTOM,
                        file_char,
                        FontId::proportional(12.0),
                        coord_color(sq),
                    );
                }
            }
        }

        if self.game.is_human_turn() && !self.thinking {
            if response.drag_started()
                && let Some(pos) = response.interact_pointer_pos()
                && let Some(sq) = square_at(rect, square, pos, flipped)
                && self
                    .game
                    .position
                    .board()
                    .piece_at(sq)
                    .is_some_and(|piece| piece.color == self.game.position.turn())
            {
                self.drag_from = Some(sq);
                self.game.selected = Some(sq);
            }

            if response.drag_stopped() {
                if let (Some(from), Some(pos)) = (self.drag_from, response.interact_pointer_pos())
                    && let Some(to) = square_at(rect, square, pos, flipped)
                {
                    self.game.drop_piece(from, to);
                }
                self.drag_from = None;
            } else if response.clicked()
                && let Some(pos) = response.interact_pointer_pos()
                && let Some(sq) = square_at(rect, square, pos, flipped)
            {
                self.game.click_square(sq);
            }
        }

        if let (Some(from), Some(pos)) = (self.drag_from, response.interact_pointer_pos())
            && let Some(piece) = self.game.position.board().piece_at(from)
        {
            paint_piece(&painter, pos, square, piece);
        }
    }

    fn promotion_dialog(&mut self, ui: &mut egui::Ui) {
        if self.game.pending_promotion.is_none() {
            return;
        }
        egui::Window::new("Promotion")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ui.ctx(), |ui| {
                ui.label("Choisissez la pièce :");
                ui.horizontal(|ui| {
                    for (role, label) in [
                        (Role::Queen, "Dame"),
                        (Role::Rook, "Tour"),
                        (Role::Bishop, "Fou"),
                        (Role::Knight, "Cavalier"),
                    ] {
                        if ui.button(label).clicked() {
                            self.game.finish_promotion(role);
                        }
                    }
                });
                if ui.button("Annuler").clicked() {
                    self.game.cancel_promotion();
                }
            });
    }
}

pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "dejavu".to_owned(),
        std::sync::Arc::new(FontData::from_static(include_bytes!(
            "../assets/DejaVuSans.ttf"
        ))),
    );
    if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
        family.insert(0, "dejavu".to_owned());
    }
    if let Some(family) = fonts.families.get_mut(&FontFamily::Monospace) {
        family.push("dejavu".to_owned());
    }
    ctx.set_fonts(fonts);
}

pub fn setup_style(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = PANEL;
    ctx.set_visuals(visuals);
}

fn square_from_view(file_idx: usize, rank_idx: usize, flipped: bool) -> Square {
    let file = if flipped { 7 - file_idx } else { file_idx };
    let rank = if flipped { rank_idx } else { 7 - rank_idx };
    Square::new((rank * 8 + file) as u32)
}

fn square_rect(board: Rect, square: f32, file_idx: usize, rank_idx: usize) -> Rect {
    let min = board.min + Vec2::new(file_idx as f32 * square, rank_idx as f32 * square);
    Rect::from_min_size(min, Vec2::splat(square))
}

fn square_at(board: Rect, square: f32, pos: Pos2, flipped: bool) -> Option<Square> {
    if !board.contains(pos) {
        return None;
    }
    let file_idx = ((pos.x - board.min.x) / square).floor() as usize;
    let rank_idx = ((pos.y - board.min.y) / square).floor() as usize;
    if file_idx > 7 || rank_idx > 7 {
        return None;
    }
    Some(square_from_view(file_idx, rank_idx, flipped))
}

fn coord_color(square: Square) -> Color32 {
    if square.is_light() {
        Color32::from_rgb(120, 80, 50)
    } else {
        Color32::from_rgb(235, 220, 190)
    }
}

fn piece_glyph(role: Role) -> &'static str {
    match role {
        Role::King => "♚",
        Role::Queen => "♛",
        Role::Rook => "♜",
        Role::Bishop => "♝",
        Role::Knight => "♞",
        Role::Pawn => "♟",
    }
}

fn paint_piece(painter: &egui::Painter, center: Pos2, square: f32, piece: Piece) {
    let font = FontId::proportional(square * 0.78);
    let glyph = piece_glyph(piece.role);
    painter.text(
        center + Vec2::new(1.5, 2.0),
        Align2::CENTER_CENTER,
        glyph,
        font.clone(),
        Color32::from_black_alpha(70),
    );
    if piece.color == Color::White {
        for offset in [
            Vec2::new(-1.2, 0.0),
            Vec2::new(1.2, 0.0),
            Vec2::new(0.0, -1.2),
            Vec2::new(0.0, 1.2),
        ] {
            painter.text(
                center + offset,
                Align2::CENTER_CENTER,
                glyph,
                font.clone(),
                Color32::from_rgb(40, 32, 24),
            );
        }
        painter.text(
            center,
            Align2::CENTER_CENTER,
            glyph,
            font,
            Color32::from_rgb(250, 248, 240),
        );
    } else {
        painter.text(
            center,
            Align2::CENTER_CENTER,
            glyph,
            font,
            Color32::from_rgb(22, 22, 24),
        );
    }
}

fn paint_captured(ui: &mut egui::Ui, capturer: Color, roles: &[Role]) {
    let prefix = if capturer == Color::White {
        "Blancs : "
    } else {
        "Noirs : "
    };
    if roles.is_empty() {
        ui.label(format!("{prefix}—"));
        return;
    }
    let victim = capturer.other();
    let glyphs: String = roles
        .iter()
        .map(|role| {
            Piece {
                color: victim,
                role: *role,
            }
            .unicode_char()
        })
        .collect();
    ui.label(format!("{prefix}{glyphs}"));
}
