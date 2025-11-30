use crate::dto::{board::Board, color::Color, direction::Direction, square::Square};

pub fn pawn_attacks(color: Color) -> Vec<u64> {
    let mut attacks: Vec<u64> = Vec::new();
    let base_attack: u64 = match color {
        Color::White => {
            // define white pawn attack for square b2
            0x400000
        }
        Color::Black => {
            // define black pawn attack for square b7
            0x400000000000
        }
    };

    let base_square: Square = match color {
        Color::White => Square::B2,
        Color::Black => Square::B7,
    };
    // println!("{} {:064b}", base_square, base_attack);

    for i in Square::A1.get_square_value().value..=Square::H8.get_square_value().value {
        let square: Square = Square::get_square(i);
        if Board::is_square_last_rank(square) {
            attacks.push(0);
            continue;
        }

        let rank_distance: i8 = Board::get_rank_distance(square, base_square);
        let file_distance: i8 = Board::get_file_distance(square, base_square);
        println!("{} {} {}", square, rank_distance, file_distance);

        let mut attack: u64 = base_attack;
        if rank_distance < 0 {
            for _ in 0..rank_distance {
                attack = Board::shift(attack, Direction::North);
            }
        } else {
            for _ in 0..rank_distance {
                attack = Board::shift(attack, Direction::South);
            }
        }

        if file_distance < 0 {
            for _ in 0..file_distance {
                attack = Board::shift(attack, Direction::West);
            }
        } else {
            for _ in 0..file_distance {
                attack = Board::shift(attack, Direction::East);
            }
        }
        println!("{} {:064b}", square, Board::shift(attack, Direction::East));

        if Board::is_pawn_starting_rank(square, color) {
            let index = square.get_index();
            let double_push: u64 = 1 << index;

            if color.get_color_value() {
                attack |= Board::shift(double_push, Direction::NorthNorth);
            } else {
                attack |= Board::shift(double_push, Direction::SouthSouth);
            }
        }

        attacks.push(attack);
    }

    attacks
}
