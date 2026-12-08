use crate::game::{attack_tables, search::search::Search, uci::uci::Uci};

pub mod dto;
pub mod game;
pub mod utils;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 1 {
        if args.len() > 3 {
            eprintln!("Usage: {} [bench [<depth>]]", args[0]);
            std::process::exit(1);
        }

        if args.get(1).map(String::as_str) == Some("bench") {
            let depth = args.get(2).and_then(|d| d.parse::<u8>().ok()).unwrap_or(5);
            Search::default().search_benchmark(depth);
            return;
        }
    }

    attack_tables::init();
    Uci::default().play();
}
