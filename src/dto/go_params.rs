use crate::dto::color::Color;
use std::{
    str::SplitWhitespace,
    time::{Duration, Instant},
};

use crate::utils::consts::OVERHEAD_MS;

/// Everything that can follow `go`. Times are in milliseconds.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct GoParams {
    pub wtime: Option<u64>,
    pub btime: Option<u64>,
    pub winc: Option<u64>,
    pub binc: Option<u64>,
    pub movestogo: Option<u32>,
    pub movetime: Option<u64>,
    pub depth: Option<u8>,
    pub nodes: Option<u64>,
    /// `mate N`: look for a mate in N moves
    pub mate: Option<u32>,
    /// search until `stop`
    pub infinite: bool,
    /// think on the opponent's time until `ponderhit` or `stop`
    pub ponder: bool,
    /// only consider these moves at the root (UCI notation, checked later)
    pub searchmoves: Vec<String>,
    /// `go perft N` (non-standard): perft divide instead of a search
    pub perft: Option<u8>,
}

const KEYWORDS: [&str; 14] = [
    "wtime",
    "btime",
    "winc",
    "binc",
    "movestogo",
    "movetime",
    "depth",
    "nodes",
    "mate",
    "infinite",
    "ponder",
    "searchmoves",
    "perft",
    "go",
];

impl GoParams {
    /// Parses the words after `go`. Unknown words and missing or malformed numbers
    /// are ignored, as the UCI protocol requires.
    pub fn parse(words: &mut SplitWhitespace) -> GoParams {
        let mut params = GoParams::default();
        let mut words = words.peekable();

        while let Some(word) = words.next() {
            match word {
                "wtime" => params.wtime = next_millis(&mut words),
                "btime" => params.btime = next_millis(&mut words),
                "winc" => params.winc = next_millis(&mut words),
                "binc" => params.binc = next_millis(&mut words),
                "movestogo" => params.movestogo = next_number(&mut words),
                "movetime" => params.movetime = next_millis(&mut words),
                "depth" => params.depth = next_number(&mut words),
                "nodes" => params.nodes = next_number(&mut words),
                "mate" => params.mate = next_number(&mut words),
                "perft" => params.perft = next_number(&mut words),
                "infinite" => params.infinite = true,
                "ponder" => params.ponder = true,
                "searchmoves" => {
                    // every following word up to the next keyword is a move
                    while let Some(mv) = words.next_if(|w| !KEYWORDS.contains(w)) {
                        params.searchmoves.push(mv.to_lowercase());
                    }
                }
                _ => {}
            }
        }
        params
    }
}

pub struct SearchLimits {
    pub depth: Option<usize>,           // from `depth`
    pub nodes: Option<u64>,             // from `nodes`
    pub soft_deadline: Option<Instant>, // don't start a new depth after this
    pub hard_deadline: Option<Instant>, // abort mid-depth after this
    pub start_time: Instant,            // For printing info
}

impl SearchLimits {
    pub fn infinite(start: Instant) -> SearchLimits {
        SearchLimits {
            depth: None,
            nodes: None,
            soft_deadline: None,
            hard_deadline: None,
            start_time: start,
        }
    }

    pub fn from_go(params: &GoParams, turn: Color, start: Instant) -> SearchLimits {
        let mut limits = SearchLimits {
            depth: params.depth.map(|d| d as usize),
            nodes: params.nodes,
            soft_deadline: None,
            hard_deadline: None,
            start_time: start,
        };

        if params.infinite {
            return limits; // no time limits at all
        }

        if let Some(movetime) = params.movetime {
            let t = Duration::from_millis(movetime.saturating_sub(OVERHEAD_MS).max(1));
            limits.soft_deadline = Some(start + t);
            limits.hard_deadline = Some(start + t);
            return limits;
        }

        let (time, inc) = if turn == Color::White {
            (params.wtime, params.winc)
        } else {
            (params.btime, params.binc)
        };

        if let Some(time) = time {
            let inc = inc.unwrap_or(0);
            let moves_left = params.movestogo.unwrap_or(25).max(1) as u64;
            let available = time.saturating_sub(OVERHEAD_MS).max(1);
            let base = time / moves_left + inc * 3 / 4;

            // at most 2× the normal budget, and never more than 1/5 of the remaining clock
            let hard = (base * 2).min(time / 5).min(available);
            let soft = base.min(hard);
            limits.soft_deadline = Some(start + Duration::from_millis(soft));
            limits.hard_deadline = Some(start + Duration::from_millis(hard));
        }

        limits
    }
}

/// Like next_number, for clock values: GUIs can send a negative time once a clock has
/// run slightly over, which must mean "no time left", not "no limit".
fn next_millis<'a>(words: &mut std::iter::Peekable<impl Iterator<Item = &'a str>>) -> Option<u64> {
    next_number::<i64>(words).map(|ms| ms.max(0) as u64)
}

/// Takes the next word if it is a number; leaves a keyword in place so it still gets parsed.
fn next_number<'a, T: std::str::FromStr>(
    words: &mut std::iter::Peekable<impl Iterator<Item = &'a str>>,
) -> Option<T> {
    let value = words.peek()?.parse().ok()?;
    words.next();
    Some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> GoParams {
        GoParams::parse(&mut line.split_whitespace())
    }

    #[test]
    fn empty() {
        assert_eq!(parse(""), GoParams::default());
    }

    #[test]
    fn clock() {
        let p = parse("wtime 300000 btime 295000 winc 2000 binc 2000 movestogo 40");
        assert_eq!(p.wtime, Some(300000));
        assert_eq!(p.btime, Some(295000));
        assert_eq!(p.winc, Some(2000));
        assert_eq!(p.binc, Some(2000));
        assert_eq!(p.movestogo, Some(40));
        assert!(!p.infinite && !p.ponder);
    }

    #[test]
    fn fixed_limits() {
        assert_eq!(parse("depth 12").depth, Some(12));
        assert_eq!(parse("nodes 1000000").nodes, Some(1000000));
        assert_eq!(parse("movetime 1500").movetime, Some(1500));
        assert_eq!(parse("mate 3").mate, Some(3));
        assert_eq!(parse("perft 5").perft, Some(5));
    }

    #[test]
    fn flags() {
        assert!(parse("infinite").infinite);
        let p = parse("ponder wtime 1000 btime 1000");
        assert!(p.ponder);
        assert_eq!(p.wtime, Some(1000));
    }

    #[test]
    fn searchmoves_stop_at_the_next_keyword() {
        let p = parse("searchmoves e2e4 D2D4 g1f3 depth 6");
        assert_eq!(p.searchmoves, ["e2e4", "d2d4", "g1f3"]);
        assert_eq!(p.depth, Some(6));
        assert_eq!(parse("depth 3 searchmoves e7e8q").searchmoves, ["e7e8q"]);
    }

    #[test]
    fn malformed_numbers_are_ignored() {
        // a missing number does not swallow the next keyword
        let p = parse("wtime btime 5000");
        assert_eq!(p.wtime, None);
        assert_eq!(p.btime, Some(5000));
        // a negative clock means no time left, not "no limit"
        assert_eq!(parse("wtime -50").wtime, Some(0));
        assert_eq!(parse("movetime -1").movetime, Some(0));
        // out-of-range values are ignored
        assert_eq!(parse("depth 300").depth, None);
        // unknown words are skipped
        assert_eq!(parse("joho depth 4 foo").depth, Some(4));
    }
}
