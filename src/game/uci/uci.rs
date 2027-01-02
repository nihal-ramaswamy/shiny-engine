use std::{
    io,
    str::SplitWhitespace,
    sync::{Arc, atomic::AtomicBool},
    thread::{self, JoinHandle},
    time::Instant,
};

use crate::{
    dto::{
        error::uci_error::UciError,
        go_params::{GoParams, SearchLimits},
        search_pool::SearchPool,
        uci_flags::UciCommand,
    },
    game::{
        evaluation::{evaluate::Evaluate, pesto::EvaluatePesto},
        position::Position,
    },
    utils::consts,
};

pub const THREADS_DEFAULT: usize = 1;
pub const THREADS_MAX: usize = 64;
pub const HASH_DEFAULT_MB: usize = 32;
pub const HASH_MAX_MB: usize = 1024;

/// An option set through `setoption name <name> value <value>`.
#[derive(Debug, PartialEq, Eq)]
enum EngineOption {
    Threads(usize),
    Hash(usize), // megabytes
}

pub struct Uci {
    join_handle: Option<JoinHandle<SearchPool>>,
    search: Option<SearchPool>,
}

impl Default for Uci {
    fn default() -> Self {
        Uci {
            join_handle: None,
            search: Some(SearchPool::default()),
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
                    self.search.as_mut().unwrap().clear();
                }
                UciCommand::Quit => {
                    self.join_handle_fn(&stop);
                    return;
                }
                UciCommand::Stop => {
                    self.join_handle_fn(&stop);
                }
                UciCommand::Uci => {
                    println!("id name {}\nid author {}", consts::NAME, consts::AUTHOR);
                    println!(
                        "option name Threads type spin default {THREADS_DEFAULT} min 1 max {THREADS_MAX}"
                    );
                    println!(
                        "option name Hash type spin default {HASH_DEFAULT_MB} min 1 max {HASH_MAX_MB}"
                    );
                    println!("uciok");
                }
                UciCommand::Eval => {
                    let eval = EvaluatePesto::default().evaluate(&position);
                    println!("{}", eval);
                }
                UciCommand::SetOption => match Self::parse_setoption(&mut words) {
                    Ok(option) => {
                        self.join_handle_fn(&stop); // never change the pool under a running search
                        let pool = self.search.as_mut().unwrap();
                        match option {
                            EngineOption::Threads(n) => pool.set_threads(n),
                            EngineOption::Hash(mb) => pool.set_hash(mb),
                        }
                    }
                    Err(err) => println!("info string {err}"),
                },
                UciCommand::IsReady => println!("readyok"),
                UciCommand::Position => match Self::parse_position(&mut words) {
                    Ok(new_position) => position = new_position,
                    Err(err) => println!("info string {err}"),
                },
                UciCommand::Go => {
                    self.join_handle_fn(&stop);

                    let start = Instant::now();
                    let params = GoParams::parse(&mut words);
                    let limits = SearchLimits::from_go(&params, position.turn, start);
                    stop.store(false, std::sync::atomic::Ordering::Relaxed);
                    let mut search = self.search.take().unwrap();
                    let stop = Arc::clone(&stop);
                    let pos = position.clone();

                    self.join_handle = Some(thread::spawn(move || {
                        let (mv, _) = search.go(&pos, &limits, &stop);
                        match mv {
                            Some(mv) => println!("bestmove {}", mv.to_uci().unwrap()),
                            None => println!("bestmove 0000"), // no legal moves: checkmate or stalemate
                        }
                        search
                    }));
                }
                UciCommand::Bench => {
                    self.join_handle_fn(&stop);
                    let word = words.next().unwrap_or("5");
                    let res = word
                        .parse::<u8>()
                        .map_err(|_| UciError::InvalidDepth(word.to_string()));

                    match res {
                        Ok(depth) => self.search.as_mut().unwrap().bench(depth),
                        Err(err) => println!("info string {err}"),
                    }
                }
                _ => continue,
            }
        }
    }

    /// `name <name> value <value>`. The name may span several words; it is matched
    /// without regard to case.
    fn parse_setoption(words: &mut SplitWhitespace) -> Result<EngineOption, UciError> {
        if words.next() != Some("name") {
            return Err(UciError::UnknownOption(String::new()));
        }
        let name = words
            .by_ref()
            .take_while(|w| *w != "value")
            .collect::<Vec<_>>()
            .join(" ");
        let value = words.next().unwrap_or("");

        let (max, make): (usize, fn(usize) -> EngineOption) = match name.to_lowercase().as_str() {
            "threads" => (THREADS_MAX, EngineOption::Threads),
            "hash" => (HASH_MAX_MB, EngineOption::Hash),
            _ => return Err(UciError::UnknownOption(name)),
        };
        match value.parse::<usize>() {
            Ok(n) if (1..=max).contains(&n) => Ok(make(n)),
            _ => Err(UciError::InvalidOptionValue(name, value.to_string())),
        }
    }

    /// `startpos [moves ...]` or `fen <fen> [moves ...]`. Returns an error (and keeps the
    /// old position) if the FEN or a move is invalid, instead of crashing the engine.
    fn parse_position(words: &mut SplitWhitespace) -> Result<Position, UciError> {
        let mut position = match words.next() {
            Some("startpos") => {
                words.next(); // "moves", if there are any
                Position::default()
            }
            Some("fen") => {
                // everything up to "moves" (or the end) is the FEN
                let fen: Vec<&str> = words.by_ref().take_while(|w| *w != "moves").collect();
                Position::from_fen(&fen.join(" "))?
            }
            Some(other) => return Err(UciError::UnknownPositionType(other.to_string())),
            None => return Err(UciError::MissingPositionType),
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
                None => return Err(UciError::IllegalMove(text.to_string())),
            }
        }
        Ok(position)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setoption(command: &str) -> Result<EngineOption, UciError> {
        Uci::parse_setoption(&mut command.split_whitespace())
    }

    #[test]
    fn setoption_threads_and_hash() {
        assert_eq!(
            setoption("name Threads value 4"),
            Ok(EngineOption::Threads(4))
        );
        assert_eq!(
            setoption("name Hash value 256"),
            Ok(EngineOption::Hash(256))
        );
    }

    #[test]
    fn setoption_name_is_case_insensitive() {
        assert_eq!(
            setoption("name threads value 2"),
            Ok(EngineOption::Threads(2))
        );
        assert_eq!(setoption("name HASH value 64"), Ok(EngineOption::Hash(64)));
    }

    #[test]
    fn setoption_rejects_bad_values() {
        for command in [
            "name Threads value 0",
            "name Threads value 65",
            "name Threads value many",
            "name Threads value",
            "name Threads",
            "name Hash value 0",
            "name Hash value 1025",
            "name Hash value -5",
        ] {
            assert!(
                matches!(setoption(command), Err(UciError::InvalidOptionValue(..))),
                "{command}"
            );
        }
    }

    #[test]
    fn setoption_rejects_unknown_names() {
        assert_eq!(
            setoption("name Clear Hash"),
            Err(UciError::UnknownOption("Clear Hash".to_string()))
        );
        assert_eq!(
            setoption("name Ponder value true"),
            Err(UciError::UnknownOption("Ponder".to_string()))
        );
        assert_eq!(
            setoption("value 4"),
            Err(UciError::UnknownOption(String::new()))
        );
        assert_eq!(setoption(""), Err(UciError::UnknownOption(String::new())));
    }

    fn fen_after(command: &str) -> Option<String> {
        Uci::parse_position(&mut command.split_whitespace())
            .ok()
            .map(|p| p.to_fen())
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

    #[test]
    fn bad_input_gives_the_reason() {
        let err = |command: &str| Uci::parse_position(&mut command.split_whitespace()).unwrap_err();
        assert_eq!(err(""), UciError::MissingPositionType);
        assert_eq!(
            err("startpo"),
            UciError::UnknownPositionType("startpo".to_string())
        );
        assert_eq!(
            err("startpos moves e2e5"),
            UciError::IllegalMove("e2e5".to_string())
        );
        assert!(matches!(
            err("fen 8/8/8/8/8/8/8/8 w - - 0 1"),
            UciError::InvalidFen(_)
        ));
    }
}
