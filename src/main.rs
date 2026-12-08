use crate::game::{attack_tables, uci::uci::Uci};

pub mod dto;
pub mod game;
pub mod utils;

fn main() {
    attack_tables::init();
    Uci::default().play();
}
