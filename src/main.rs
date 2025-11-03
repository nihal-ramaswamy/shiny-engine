use crate::dto::{file::File, rank::Rank};

pub mod dto;
pub mod utils;

fn main() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    println!("{}", fen);

    println!("Rank 1: {:#064b}", Rank::Rank1.get_rank_value());
    println!("Rank 2: {:064b}", Rank::Rank2.get_rank_value());
    println!("Rank 3: {:064b}", Rank::Rank3.get_rank_value());
    println!("Rank 4: {:064b}", Rank::Rank4.get_rank_value());
    println!("Rank 5: {:064b}", Rank::Rank5.get_rank_value());
    println!("Rank 6: {:064b}", Rank::Rank6.get_rank_value());
    println!("Rank 7: {:064b}", Rank::Rank7.get_rank_value());
    println!("Rank 8: {:064b}", Rank::Rank8.get_rank_value());

    println!("File A: {:064b}", File::A.get_file_value());
    println!("File B: {:064b}", File::B.get_file_value());
    println!("File C: {:064b}", File::C.get_file_value());
    println!("File D: {:064b}", File::D.get_file_value());
    println!("File E: {:064b}", File::E.get_file_value());
    println!("File F: {:064b}", File::F.get_file_value());
    println!("File G: {:064b}", File::G.get_file_value());
    println!("File H: {:064b}", File::H.get_file_value());
}
