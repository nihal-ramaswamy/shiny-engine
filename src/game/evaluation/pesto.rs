use crate::{dto::color::Color, game::evaluation::evaluate::Evaluate};
use std::sync::LazyLock;

use crate::{dto::piece::Piece, game::position::Position};

#[derive(Default, Debug)]
pub struct EvaluatePesto {}

// https://chessprogramming.org/PeSTO's_Evaluation_Function
const WHITE: usize = 0;
const BLACK: usize = 1;

const MG_VALUE: [i32; 6] = [82, 337, 365, 477, 1025, 0];
const EG_VALUE: [i32; 6] = [94, 281, 297, 512, 936, 0];

const MG_PAWN_TABLE: [i32; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0, 98, 134, 61, 95, 68, 126, 34, -11, -6, 7, 26, 31, 65, 56, 25, -20, -14,
    13, 6, 21, 23, 12, 17, -23, -27, -2, -5, 12, 17, 6, 10, -25, -26, -4, -4, -10, 3, 3, 33, -12,
    -35, -1, -20, -23, -15, 24, 38, -22, 0, 0, 0, 0, 0, 0, 0, 0,
];

const EG_PAWN_TABLE: [i32; 64] = [
    0, 0, 0, 0, 0, 0, 0, 0, 178, 173, 158, 134, 147, 132, 165, 187, 94, 100, 85, 67, 56, 53, 82,
    84, 32, 24, 13, 5, -2, 4, 17, 17, 13, 9, -3, -7, -7, -8, 3, -1, 4, 7, -6, 1, 0, -5, -1, -8, 13,
    8, 8, 10, 13, 0, 2, -7, 0, 0, 0, 0, 0, 0, 0, 0,
];

const MG_KNIGHT_TABLE: [i32; 64] = [
    -167, -89, -34, -49, 61, -97, -15, -107, -73, -41, 72, 36, 23, 62, 7, -17, -47, 60, 37, 65, 84,
    129, 73, 44, -9, 17, 19, 53, 37, 69, 18, 22, -13, 4, 16, 13, 28, 19, 21, -8, -23, -9, 12, 10,
    19, 17, 25, -16, -29, -53, -12, -3, -1, 18, -14, -19, -105, -21, -58, -33, -17, -28, -19, -23,
];

const EG_KNIGHT_TABLE: [i32; 64] = [
    -58, -38, -13, -28, -31, -27, -63, -99, -25, -8, -25, -2, -9, -25, -24, -52, -24, -20, 10, 9,
    -1, -9, -19, -41, -17, 3, 22, 22, 22, 11, 8, -18, -18, -6, 16, 25, 16, 17, 4, -18, -23, -3, -1,
    15, 10, -3, -20, -22, -42, -20, -10, -5, -2, -20, -23, -44, -29, -51, -23, -15, -22, -18, -50,
    -64,
];

const MG_BISHOP_TABLE: [i32; 64] = [
    -29, 4, -82, -37, -25, -42, 7, -8, -26, 16, -18, -13, 30, 59, 18, -47, -16, 37, 43, 40, 35, 50,
    37, -2, -4, 5, 19, 50, 37, 37, 7, -2, -6, 13, 13, 26, 34, 12, 10, 4, 0, 15, 15, 15, 14, 27, 18,
    10, 4, 15, 16, 0, 7, 21, 33, 1, -33, -3, -14, -21, -13, -12, -39, -21,
];

const EG_BISHOP_TABLE: [i32; 64] = [
    -14, -21, -11, -8, -7, -9, -17, -24, -8, -4, 7, -12, -3, -13, -4, -14, 2, -8, 0, -1, -2, 6, 0,
    4, -3, 9, 12, 9, 14, 10, 3, 2, -6, 3, 13, 19, 7, 10, -3, -9, -12, -3, 8, 10, 13, 3, -7, -15,
    -14, -18, -7, -1, 4, -9, -15, -27, -23, -9, -23, -5, -9, -16, -5, -17,
];

const MG_ROOK_TABLE: [i32; 64] = [
    32, 42, 32, 51, 63, 9, 31, 43, 27, 32, 58, 62, 80, 67, 26, 44, -5, 19, 26, 36, 17, 45, 61, 16,
    -24, -11, 7, 26, 24, 35, -8, -20, -36, -26, -12, -1, 9, -7, 6, -23, -45, -25, -16, -17, 3, 0,
    -5, -33, -44, -16, -20, -9, -1, 11, -6, -71, -19, -13, 1, 17, 16, 7, -37, -26,
];

const EG_ROOK_TABLE: [i32; 64] = [
    13, 10, 18, 15, 12, 12, 8, 5, 11, 13, 13, 11, -3, 3, 8, 3, 7, 7, 7, 5, 4, -3, -5, -3, 4, 3, 13,
    1, 2, 1, -1, 2, 3, 5, 8, 4, -5, -6, -8, -11, -4, 0, -5, -1, -7, -12, -8, -16, -6, -6, 0, 2, -9,
    -9, -11, -3, -9, 2, 3, -1, -5, -13, 4, -20,
];

const MG_QUEEN_TABLE: [i32; 64] = [
    -28, 0, 29, 12, 59, 44, 43, 45, -24, -39, -5, 1, -16, 57, 28, 54, -13, -17, 7, 8, 29, 56, 47,
    57, -27, -27, -16, -16, -1, 17, -2, 1, -9, -26, -9, -10, -2, -4, 3, -3, -14, 2, -11, -2, -5, 2,
    14, 5, -35, -8, 11, 2, 8, 15, -3, 1, -1, -18, -9, 10, -15, -25, -31, -50,
];

const EG_QUEEN_TABLE: [i32; 64] = [
    -9, 22, 22, 27, 27, 19, 10, 20, -17, 20, 32, 41, 58, 25, 30, 0, -20, 6, 9, 49, 47, 35, 19, 9,
    3, 22, 24, 45, 57, 40, 57, 36, -18, 28, 19, 47, 31, 34, 39, 23, -16, -27, 15, 6, 9, 17, 10, 5,
    -22, -23, -30, -16, -16, -23, -36, -32, -33, -28, -22, -43, -5, -32, -20, -41,
];

const MG_KING_TABLE: [i32; 64] = [
    -65, 23, 16, -15, -56, -34, 2, 13, 29, -1, -20, -7, -8, -4, -38, -29, -9, 24, 2, -16, -20, 6,
    22, -22, -17, -20, -12, -27, -30, -25, -14, -36, -49, -1, -27, -39, -46, -44, -33, -51, -14,
    -14, -22, -46, -44, -30, -15, -27, 1, 7, -8, -64, -43, -16, 9, 8, -15, 36, 12, -54, 8, -28, 24,
    14,
];

const EG_KING_TABLE: [i32; 64] = [
    -74, -35, -18, -18, -11, 15, 4, -17, -12, 17, 14, 17, 17, 38, 23, 11, 10, 17, 23, 15, 20, 45,
    44, 13, -8, 22, 24, 27, 26, 33, 26, 3, -18, -4, 21, 24, 27, 23, 9, -11, -19, -3, 11, 21, 23,
    16, 7, -9, -27, -11, 4, 13, 14, 4, -5, -17, -53, -34, -21, -11, -28, -14, -24, -43,
];

const MG_PESTO_TABLE: [[i32; 64]; 6] = [
    MG_PAWN_TABLE,
    MG_KNIGHT_TABLE,
    MG_BISHOP_TABLE,
    MG_ROOK_TABLE,
    MG_QUEEN_TABLE,
    MG_KING_TABLE,
];

const EG_PESTO_TABLE: [[i32; 64]; 6] = [
    EG_PAWN_TABLE,
    EG_KNIGHT_TABLE,
    EG_BISHOP_TABLE,
    EG_ROOK_TABLE,
    EG_QUEEN_TABLE,
    EG_KING_TABLE,
];

const GAME_PHASE_INC: [u8; 12] = [0, 1, 1, 2, 4, 0, 0, 1, 1, 2, 4, 0];

static MG_TABLE: LazyLock<[[i32; 64]; 12]> = LazyLock::new(EvaluatePesto::generate_mg_table);
static EG_TABLE: LazyLock<[[i32; 64]; 12]> = LazyLock::new(EvaluatePesto::generate_eg_table);

impl EvaluatePesto {
    fn flip(sq: usize) -> usize {
        sq ^ 56
    }

    fn generate_mg_table() -> [[i32; 64]; 12] {
        let mut mg_table_init: [[i32; 64]; 12] = [[0; 64]; 12];

        for p in [
            Piece::WhitePawn,
            Piece::WhiteKnight,
            Piece::WhiteBishop,
            Piece::WhiteRook,
            Piece::WhiteQueen,
            Piece::WhiteKing,
        ] {
            let p_value: usize = p.to_index() as usize;
            for sq in 0..64 {
                mg_table_init[p.to_index() as usize][sq] =
                    MG_VALUE[p_value] + MG_PESTO_TABLE[p_value][Self::flip(sq)];
                mg_table_init[(p.to_index() + 6) as usize][sq] =
                    MG_VALUE[p_value] + MG_PESTO_TABLE[p_value][sq];
            }
        }

        mg_table_init
    }

    fn generate_eg_table() -> [[i32; 64]; 12] {
        let mut eg_table_init: [[i32; 64]; 12] = [[0; 64]; 12];

        for p in [
            Piece::WhitePawn,
            Piece::WhiteKnight,
            Piece::WhiteBishop,
            Piece::WhiteRook,
            Piece::WhiteQueen,
            Piece::WhiteKing,
        ] {
            let p_value: usize = p.to_index() as usize;
            for sq in 0..64 {
                eg_table_init[p.to_index() as usize][sq] =
                    EG_VALUE[p_value] + EG_PESTO_TABLE[p_value][Self::flip(sq)];
                eg_table_init[(p.to_index() + 6) as usize][sq] =
                    EG_VALUE[p_value] + EG_PESTO_TABLE[p_value][sq];
            }
        }

        eg_table_init
    }

    pub fn init() {
        LazyLock::force(&MG_TABLE);
        LazyLock::force(&EG_TABLE);
    }
}

impl Evaluate for EvaluatePesto {
    /// PeSTO evaluation, in centipawns, from the side to move's point of view
    /// (positive = good for the side to move).
    fn evaluate(&self, pos: &Position) -> i32 {
        let mut mg: [i32; 2] = [0, 0];
        let mut eg: [i32; 2] = [0, 0];
        let mut game_phase: i32 = 0;

        for sq in 0..64 {
            let pc = pos.piece_at(sq);
            if pc != Piece::Empty {
                let side = if pc.get_piece_color() == Color::White {
                    WHITE
                } else {
                    BLACK
                };
                mg[side] += MG_TABLE[pc.to_index() as usize][sq as usize];
                eg[side] += EG_TABLE[pc.to_index() as usize][sq as usize];
                game_phase += GAME_PHASE_INC[pc.to_index() as usize] as i32;
            }
        }

        let (us, them) = if pos.turn == Color::White {
            (WHITE, BLACK)
        } else {
            (BLACK, WHITE)
        };
        let mg_score = mg[us] - mg[them];
        let eg_score = eg[us] - eg[them];

        let mg_phase = game_phase.min(24); // more than 24 only after an early promotion
        let eg_phase = 24 - mg_phase;

        (mg_score * mg_phase + eg_score * eg_phase) / 24
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    const POSITIONS: [&str; 6] = [
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1",
        "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
        "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - - 0 10",
        "4k3/8/8/8/8/8/4P3/4K3 w - - 0 1",
        "6k1/5ppp/8/8/8/8/1P6/6K1 b - - 0 1",
    ];

    fn eval(fen: &str) -> i32 {
        EvaluatePesto::default().evaluate(&Position::from_fen(fen).unwrap())
    }

    /// The same position with colours swapped: ranks flipped, piece colours and side to
    /// move swapped. A correct evaluation scores both exactly the same.
    fn mirror(fen: &str) -> String {
        let fields: Vec<&str> = fen.split_whitespace().collect();
        let swap = |c: char| {
            if c.is_ascii_uppercase() {
                c.to_ascii_lowercase()
            } else {
                c.to_ascii_uppercase()
            }
        };
        let board: Vec<String> = fields[0]
            .split('/')
            .rev()
            .map(|rank| rank.chars().map(swap).collect())
            .collect();
        let side = if fields[1] == "w" { "b" } else { "w" };
        let castling = if fields[2] == "-" {
            "-".to_string()
        } else {
            "KQkq"
                .chars()
                .filter(|c| fields[2].contains(swap(*c)))
                .collect()
        };
        format!("{} {side} {castling} - 0 1", board.join("/"))
    }

    // ---------- known values ----------

    #[test]
    fn start_position_is_level() {
        assert_eq!(eval(START), 0);
        assert_eq!(
            eval("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR b KQkq - 0 1"),
            0
        );
    }

    #[test]
    fn king_and_pawn_by_hand() {
        // pure endgame (phase 0), so only the eg values count:
        // white pawn e2: 94 + 13, both kings on e1/e8 cancel out
        assert_eq!(eval("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1"), 107);
        assert_eq!(eval("4k3/8/8/8/8/8/4P3/4K3 b - - 0 1"), -107);
    }

    #[test]
    fn knight_by_hand_blends_the_phases() {
        // one knight: phase 1 of 24
        // mg: knight f1 337 - 28 = 309; eg: 281 - 18 = 263 (kings cancel out)
        // (309 * 1 + 263 * 23) / 24 = 6358 / 24 = 264
        assert_eq!(eval("4k3/8/8/8/8/8/8/4KN2 w - - 0 1"), 264);
    }

    #[test]
    fn piece_values_from_the_tables() {
        // every table entry is piece value + square bonus
        for (index, &value) in MG_VALUE.iter().enumerate() {
            for sq in 0..64 {
                assert_eq!(MG_TABLE[index][sq], value + MG_PESTO_TABLE[index][sq ^ 56]);
                assert_eq!(MG_TABLE[index + 6][sq], value + MG_PESTO_TABLE[index][sq]);
            }
        }
        assert_eq!(EG_VALUE, [94, 281, 297, 512, 936, 0]);
        assert_eq!(MG_VALUE, [82, 337, 365, 477, 1025, 0]);
    }

    // ---------- structure ----------

    #[test]
    fn side_to_move_flips_the_sign() {
        for fen in POSITIONS {
            let other_side = if fen.contains(" w ") {
                fen.replacen(" w ", " b ", 1)
            } else {
                fen.replacen(" b ", " w ", 1)
            };
            // this position may be invalid with the other side to move (en passant,
            // the side not to move in check), so only compare when it parses
            if let Ok(pos) = Position::from_fen(&other_side) {
                assert_eq!(EvaluatePesto::default().evaluate(&pos), -eval(fen), "{fen}");
            }
        }
    }

    #[test]
    fn mirrored_positions_score_the_same() {
        for fen in POSITIONS {
            let mirrored = mirror(fen);
            assert_eq!(eval(&mirrored), eval(fen), "{fen} vs {mirrored}");
        }
    }

    #[test]
    fn far_advanced_pawns_are_worth_more() {
        // PeSTO's tables are tuned, not smooth (in the endgame a pawn is worth less on
        // e4 than on e2), but pawns close to promotion are clearly worth more
        let e2 = eval("7k/8/8/8/8/8/4P3/K7 w - - 0 1");
        let e6 = eval("7k/8/4P3/8/8/8/8/K7 w - - 0 1");
        let e7 = eval("7k/4P3/8/8/8/8/8/K7 w - - 0 1");
        assert!(e2 < e6 && e6 < e7, "e2 {e2}, e6 {e6}, e7 {e7}");
    }

    #[test]
    fn extra_material_wins() {
        assert!(eval("3qk3/8/8/8/8/8/8/3QKQ2 w - - 0 1") > 800);
        assert!(eval("3qk3/8/8/8/8/8/8/3QKQ2 b - - 0 1") < -800);
        assert!(eval("4k3/8/8/8/8/8/8/R3K3 w - - 0 1") > 400);
    }

    #[test]
    fn phase_is_capped_after_promotion() {
        // full material plus a promoted queen: phase 28, capped at 24,
        // so the score is the middlegame score alone
        let fen = "rnbqkbnr/pppppppp/8/8/8/8/QPPPPPPP/RNBQKBNR w KQkq - 0 1";
        let pos = Position::from_fen(fen).unwrap();
        let mut mg = 0;
        for sq in 0..64u8 {
            let pc = pos.piece_at(sq);
            if pc != Piece::Empty {
                let sign = if pc.get_piece_color() == Color::White {
                    1
                } else {
                    -1
                };
                mg += sign * MG_TABLE[pc.to_index() as usize][sq as usize];
            }
        }
        assert_eq!(EvaluatePesto::default().evaluate(&pos), mg);
    }
}
