// Modules are laid out as foo/foo.rs (search::search, uci::uci, ...)
#![allow(clippy::module_inception)]

use crate::game::{
    attack_tables, datagen,
    evaluation::{evaluate::Evaluate, pesto::EvaluatePesto},
    position::Position,
    search::search::Search,
    uci::uci::Uci,
};
use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

pub mod dto;
pub mod game;
pub mod utils;

/// Shiny Engine: a UCI chess engine. With no subcommand it speaks UCI on stdin/stdout.
#[derive(Parser, Debug)]
#[command(name = "shiny_engine", version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Search a fixed set of positions and print nodes and nps
    Bench {
        /// Search depth
        #[arg(default_value_t = 5)]
        depth: u8,
    },
    /// Print the static evaluation of a position
    Eval {
        /// Position in FEN, in quotes
        fen: String,
    },
    /// Generate training data from self-play games
    Datagen(DatagenArgs),
}

#[derive(Args, Debug)]
pub struct DatagenArgs {
    /// Output folder; each thread writes its own file
    #[arg(long)]
    pub out: PathBuf,

    /// Folder with Syzygy tables; games end at 5 pieces with the exact result
    #[arg(long)]
    pub syzygy: Option<PathBuf>,

    /// Max depth to search till
    #[arg(long, default_value_t = 100)]
    pub depth: usize,

    /// Games played in parallel
    #[arg(long, default_value_t = 10)]
    pub threads: usize,

    /// Stop after writing this many positions
    #[arg(long, default_value_t = 1_000_000)]
    pub positions: u64,

    /// Node limit per move
    #[arg(long, default_value_t = 5_000)]
    pub nodes: u64,

    /// TT size
    #[arg(long, default_value_t = 16)]
    pub tt_size: usize,

    /// Network file to evaluate with (PeSTO if not given)
    #[arg(long)]
    pub net: Option<PathBuf>,

    #[command(flatten)]
    pub opening: OpeningArgs,

    #[command(flatten)]
    pub adjudication: AdjudicationArgs,
}

#[derive(Args, Debug)]
#[command(next_help_heading = "Openings")]
pub struct OpeningArgs {
    /// Random moves at the start of each game
    #[arg(long, default_value_t = 8)]
    pub random_plies: u32,

    /// Discard the game if the first search scores beyond this (centipawns)
    #[arg(long, default_value_t = 1000)]
    pub opening_max_score: i32,

    /// Start from positions in this EPD book instead of random moves
    #[arg(long)]
    pub book: Option<PathBuf>,
}

#[derive(Args, Debug)]
#[command(next_help_heading = "Adjudication")]
pub struct AdjudicationArgs {
    /// |score| at or above this counts towards a win (centipawns)
    #[arg(long, default_value_t = 2500)]
    pub win_score: i32,

    /// Plies in a row above win-score before the game is called
    #[arg(long, default_value_t = 4)]
    pub win_plies: u32,

    /// |score| at or below this counts towards a draw (centipawns)
    #[arg(long, default_value_t = 10)]
    pub draw_score: i32,

    /// Plies in a row below draw-score before the game is called
    #[arg(long, default_value_t = 10)]
    pub draw_plies: u32,

    /// Draw adjudication only starts after this ply
    #[arg(long, default_value_t = 80)]
    pub draw_after: u32,

    /// Hard cap on game length; the game is scored as a draw
    #[arg(long, default_value_t = 400)]
    pub max_plies: u32,
}

fn main() {
    let cli = Cli::parse();
    attack_tables::init();

    match cli.command {
        None => Uci::default().play(),
        Some(Command::Bench { depth }) => Search::default().search_benchmark(depth),
        Some(Command::Eval { fen }) => {
            let res = Position::from_fen(&fen);
            match res {
                Ok(fen) => println!("{}", EvaluatePesto::default().evaluate(&fen)),
                Err(e) => panic!("Invalid fen: {}", e),
            }
        }
        Some(Command::Datagen(args)) => {
            datagen::datagen::Datagen::datagen(args);
        }
    }
}
