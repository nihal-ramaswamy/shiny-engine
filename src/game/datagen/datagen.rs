use std::{
    fs::{self, File},
    io::{BufWriter, Write},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use shakmaty::Chess;
use shakmaty_syzygy::Tablebase;

use crate::{
    DatagenArgs,
    dto::transposition_table::TranspositionTable,
    game::{position::Position, search::search::Search},
    utils::consts::STARTPOS,
};

pub struct Datagen;

impl Datagen {
    pub fn datagen(args: DatagenArgs) {
        fs::create_dir_all(&args.out).expect("cannot create output folder");

        // Owns the file text; lives until datagen() returns, so borrows from it are fine
        let book_text: Option<String> = args
            .opening
            .book
            .as_ref()
            .map(|path| fs::read_to_string(path).expect("cannot open book"));

        let tables: Option<Tablebase<Chess>> = args.syzygy.as_ref().map(|dir| {
            let mut t = Tablebase::new();
            let n = t.add_directory(dir).expect("cannot read syzygy folder");
            assert!(n > 0, "no Syzygy tables in {}", dir.display());
            eprintln!("loaded {n} Syzygy tables");
            t
        });

        let positions: Vec<&str> = match &book_text {
            Some(text) => text.lines().collect(),
            None => vec![STARTPOS],
        };
        eprintln!("loaded {} opening positions", positions.len());

        let written = AtomicU64::new(0); // positions written, all threads
        let stop = Arc::new(AtomicBool::new(false));
        let start = Instant::now();

        thread::scope(|s| {
            for id in 0..args.threads {
                let (args, stop, written, pos, eg_tables) =
                    (&args, &stop, &written, &positions, &tables);
                s.spawn(move || Self::worker(id, args, written, stop, pos, eg_tables.as_ref()));
            }

            while !stop.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_secs(5));
                let n = written.load(Ordering::Relaxed);
                let secs = start.elapsed().as_secs_f64();
                eprintln!(
                    "{n} / {} positions ({:.0} pos/s)",
                    args.positions,
                    n as f64 / secs
                );
            }
        });
        eprintln!(
            "done: {} positions in {:.0?}",
            written.load(Ordering::Relaxed),
            start.elapsed()
        );
    }

    fn worker(
        id: usize,
        args: &DatagenArgs,
        written: &AtomicU64,
        stop: &Arc<AtomicBool>,
        positions: &[&str],
        eg_tables: Option<&Tablebase<Chess>>,
    ) {
        let tt = Arc::new(TranspositionTable::with_size_mb(args.tt_size));
        let mut search = Search::with_tt(tt, Arc::new(AtomicU64::new(0)));

        let path = args.out.join(format!("data_{id}.txt"));
        let mut out = BufWriter::new(File::create(&path).expect("cannot create output file"));

        while !stop.load(Ordering::Relaxed) {
            let mut pos: Position;
            loop {
                let index = rand::random_range(0..positions.len());
                let temp = Position::from_fen(positions[index]);
                match temp {
                    Ok(p) => {
                        pos = p;
                        break;
                    }
                    Err(e) => println!("invalid fen: {}", e),
                }
            }

            let datapoints = search.datagen(&mut pos, args, stop, eg_tables);

            if let Some((points, result)) = datapoints {
                for p in &points {
                    writeln!(out, "{} | {} | {:.1}", p.fen, p.score, result).expect("write failed")
                }

                let total =
                    written.fetch_add(points.len() as u64, Ordering::Relaxed) + points.len() as u64;
                if total >= args.positions {
                    stop.store(true, Ordering::Relaxed)
                }
            }
        }
        out.flush().expect("flush failed");
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use clap::Parser;

    use super::*;
    use crate::{Cli, Command};

    /// A fresh, empty folder per test, removed when dropped
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("shiny_{name}_{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("cannot create temp dir");
            TempDir(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn args(out: &Path, extra: &[&str]) -> DatagenArgs {
        let out = out.to_str().expect("utf-8 temp path");
        let mut argv = vec!["shiny_engine", "datagen", "--out", out, "--nodes", "200"];
        argv.extend(extra);
        match Cli::try_parse_from(argv).expect("valid args").command {
            Some(Command::Datagen(args)) => args,
            _ => unreachable!(),
        }
    }

    /// Every line of every data file, with the file count
    fn read_output(dir: &Path) -> (usize, Vec<String>) {
        let files: Vec<_> = fs::read_dir(dir)
            .expect("output folder")
            .map(|e| e.expect("dir entry").path())
            .filter(|p| p.extension().is_some_and(|ext| ext == "txt"))
            .collect();
        let lines = files
            .iter()
            .flat_map(|f| {
                fs::read_to_string(f)
                    .expect("readable data file")
                    .lines()
                    .map(String::from)
                    .collect::<Vec<_>>()
            })
            .collect();
        (files.len(), lines)
    }

    #[test]
    fn writes_the_target_count_with_one_file_per_thread() {
        let dir = TempDir::new("datagen_threads");
        Datagen::datagen(args(
            &dir.0,
            &["--threads", "2", "--positions", "40", "--max-plies", "60"],
        ));

        let (files, lines) = read_output(&dir.0);
        assert_eq!(files, 2);
        assert!(lines.len() >= 40, "only {} positions written", lines.len());

        for line in &lines {
            let parts: Vec<&str> = line.split(" | ").collect();
            assert_eq!(parts.len(), 3, "bad line: {line}");
            Position::from_fen(parts[0]).unwrap_or_else(|e| panic!("bad fen in {line}: {e}"));
            parts[1]
                .parse::<i32>()
                .unwrap_or_else(|_| panic!("bad score in {line}"));
            assert!(
                ["0.0", "0.5", "1.0"].contains(&parts[2]),
                "bad result in {line}"
            );
        }
    }

    #[test]
    fn games_start_from_the_book() {
        let dir = TempDir::new("datagen_book");
        let book_fen = "4k3/8/8/8/8/8/8/3QK3 b - - 0 1";
        let book = dir.0.join("book.epd");
        fs::write(&book, format!("{book_fen}\n")).expect("write book");
        let out = dir.0.join("out");

        Datagen::datagen(args(
            &out,
            &[
                "--book",
                book.to_str().unwrap(),
                "--threads",
                "1",
                "--positions",
                "1",
                "--random-plies",
                "0",
                "--opening-max-score",
                "5000",
                "--max-plies",
                "2",
            ],
        ));

        let (_, lines) = read_output(&out);
        let first = lines.first().expect("nothing written");
        assert!(
            first.starts_with(book_fen),
            "game did not start from the book: {first}"
        );
    }
}
