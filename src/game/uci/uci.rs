use std::{
    io,
    str::SplitWhitespace,
    sync::{Arc, atomic::AtomicBool},
    thread::{self, JoinHandle},
    time::Instant,
};

use crate::{
    dto::{
        go_params::{GoParams, SearchLimits},
        uci_flags::UciCommand,
    },
    game::{position::Position, search::search::Search},
    utils::consts,
};

pub struct Uci {
    join_handle: Option<JoinHandle<Search>>,
    search: Option<Search>,
}

impl Default for Uci {
    fn default() -> Self {
        Uci {
            join_handle: None,
            search: Some(Search::default()),
        }
    }
}

impl Uci {
    fn join_handle_fn(&mut self, stop: &Arc<AtomicBool>) {
        stop.store(true, std::sync::atomic::Ordering::Relaxed);

        if let Some(handle) = self.join_handle.take() {
            self.search = Some(handle.join().unwrap());
        }
    }
    pub fn play(&mut self) {
        let mut position = Position::default();
        let mut input = String::new();
        let stop = Arc::new(AtomicBool::new(false));

        loop {
            // read_line appends to the buffer, so empty it before every line
            input.clear();
            let bytes = io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");

            if bytes == 0 {
                return;
            }

            let mut words = input.split_whitespace();
            let Some(command) = words.next() else {
                continue;
            };

            // unknown commands are ignored
            let Some(uci_code) = UciCommand::from_token(command) else {
                continue;
            };

            match uci_code {
                UciCommand::UciNewGame => {
                    self.join_handle_fn(&stop);
                    self.search = Some(Search::default());
                }
                UciCommand::Quit => {
                    self.join_handle_fn(&stop);
                    return;
                }
                UciCommand::Stop => {
                    self.join_handle_fn(&stop);
                }
                UciCommand::Uci => println!(
                    "id name {}\nid author {}\nuciok",
                    consts::NAME,
                    consts::AUTHOR
                ),
                UciCommand::IsReady => println!("readyok"),
                UciCommand::Position => {
                    if let Some(new_position) = Self::parse_position(&mut words) {
                        position = new_position;
                    }
                }
                UciCommand::Go => {
                    self.join_handle_fn(&stop);

                    let start = Instant::now();
                    let params = GoParams::parse(&mut words);
                    let limits = SearchLimits::from_go(&params, position.turn, start);
                    stop.store(false, std::sync::atomic::Ordering::Relaxed);
                    let mut search = self.search.take().unwrap();
                    let stop = Arc::clone(&stop);
                    let mut pos = position.clone();

                    self.join_handle = Some(thread::spawn(move || {
                        let moves = search.search(&mut pos, &limits, &stop, false);
                        match moves.0 {
                            Some(mv) => println!("bestmove {}", mv.to_uci().unwrap()),
                            None => println!("bestmove 0000"), // no legal moves: checkmate or stalemate
                        }
                        search
                    }));
                }
                UciCommand::Bench => {
                    self.join_handle_fn(&stop);
                    let res = words.next().unwrap_or("5").parse::<u8>();

                    match res {
                        Ok(depth) => self.search.as_mut().unwrap().search_benchmark(depth),
                        Err(_) => println!("info string invalid depth"),
                    }
                }
                _ => continue,
            }
        }
    }

    /// `startpos [moves ...]` or `fen <fen> [moves ...]`. Returns None (and keeps the
    /// old position) if the FEN or a move is invalid, instead of crashing the engine.
    fn parse_position(words: &mut SplitWhitespace) -> Option<Position> {
        let mut position = match words.next() {
            Some("startpos") => {
                words.next(); // "moves", if there are any
                Position::default()
            }
            Some("fen") => {
                // everything up to "moves" (or the end) is the FEN
                let fen: Vec<&str> = words.by_ref().take_while(|w| *w != "moves").collect();
                match Position::from_fen(&fen.join(" ")) {
                    Ok(pos) => pos,
                    Err(err) => {
                        println!("info string invalid fen: {err:?}");
                        return None;
                    }
                }
            }
            _ => {
                println!("info string position needs startpos or fen");
                return None;
            }
        };

        // play the moves after "moves"
        for text in words {
            let mv = position
                .get_legal_moves()
                .into_iter()
                .find(|mv| mv.to_uci().as_deref() == Some(text));
            match mv {
                Some(mv) => {
                    position.make_move(mv, false);
                }
                None => {
                    println!("info string illegal move {text}");
                    return None;
                }
            }
        }
        Some(position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fen_after(command: &str) -> Option<String> {
        Uci::parse_position(&mut command.split_whitespace()).map(|p| p.to_fen())
    }

    #[test]
    fn startpos() {
        assert_eq!(
            fen_after("startpos").unwrap(),
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1"
        );
    }

    #[test]
    fn startpos_with_moves() {
        assert_eq!(
            fen_after("startpos moves e2e4 e7e5 g1f3").unwrap(),
            "rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2"
        );
    }

    #[test]
    fn fen_with_moves() {
        assert_eq!(
            fen_after("fen r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1 moves e1g1").unwrap(),
            "r3k2r/8/8/8/8/8/8/R4RK1 b kq - 1 1"
        );
    }

    #[test]
    fn bad_input_gives_none() {
        assert_eq!(fen_after(""), None);
        assert_eq!(fen_after("startpo"), None);
        assert_eq!(fen_after("startpos moves e2e5"), None);
        assert_eq!(fen_after("fen 8/8/8/8/8/8/8/8 w - - 0 1"), None);
    }
}
