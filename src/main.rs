use crate::game::{attack_tables, position::Position};

pub mod dto;
pub mod game;
pub mod utils;

fn main() {
    let pos: Position = Position::default();
    println!("{pos}");

    attack_tables::init();
}
