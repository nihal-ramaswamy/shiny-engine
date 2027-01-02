use std::{fs, path::Path, sync::OnceLock};

use crate::{
    dto::{color::Color, piece::Piece},
    game::{evaluation::evaluate::Evaluate, position::Position},
};

const INPUTS: usize = 768;
const FILE_SIZE: usize = (INPUTS + 1) * 2; // weights + bias, i16 each
const MAX_EVAL: i32 = 30_000; // stay well away from mate scores

static NETWORK: OnceLock<LinearNet> = OnceLock::new();

#[derive(Debug)]
pub struct LinearNet {
    weights: [i16; INPUTS],
    bias: i16,
}

impl LinearNet {
    pub fn load(path: &Path) -> Self {
        let bytes =
            fs::read(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
        Self::from_bytes(&bytes)
            .unwrap_or_else(|| panic!("{} is not a valid network", path.display()))
    }

    pub fn get() -> Option<&'static LinearNet> {
        NETWORK.get()
    }

    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        if bytes.len() != FILE_SIZE {
            return None;
        }
        let value = |i: usize| i16::from_le_bytes([bytes[2 * i], bytes[2 * i + 1]]);
        Some(LinearNet {
            weights: std::array::from_fn(value),
            bias: value(INPUTS),
        })
    }
}

impl Evaluate for LinearNet {
    fn evaluate(&self, pos: &Position) -> i32 {
        let mut white = self.bias as i32;
        for sq in 0..64u8 {
            let piece = pos.piece_at(sq);
            if piece != Piece::Empty {
                white += self.weights[piece.to_index() as usize * 64 + sq as usize] as i32;
            }
        }
        let white = white.clamp(-MAX_EVAL, MAX_EVAL);
        match pos.turn {
            Color::White => white,
            Color::Black => -white,
        }
    }
}
