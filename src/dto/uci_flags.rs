/// Commands the engine understands: the standard UCI commands (GUI -> engine)
/// plus a few non-standard debugging commands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UciCommand {
    // ---------- standard UCI ----------
    Uci,
    Debug,
    IsReady,
    SetOption,
    Register,
    UciNewGame,
    Position,
    Go,
    Stop,
    PonderHit,
    Quit,

    // ---------- non-standard, for debugging ----------
    /// `d`: print the board, FEN and hash
    Display,
    /// `eval`: print the static evaluation
    Eval,

    /// `bench [depth]`: search a fixed set of positions and report nodes and speed
    /// TODO: bench [limit] [limit type: depth, perft, nodes, movetime in ms] [TT size in MB] [number of search threads]
    Bench,
}

impl UciCommand {
    pub fn as_str(&self) -> &'static str {
        match self {
            UciCommand::Uci => "uci",
            UciCommand::Debug => "debug",
            UciCommand::IsReady => "isready",
            UciCommand::SetOption => "setoption",
            UciCommand::Register => "register",
            UciCommand::UciNewGame => "ucinewgame",
            UciCommand::Position => "position",
            UciCommand::Go => "go",
            UciCommand::Stop => "stop",
            UciCommand::PonderHit => "ponderhit",
            UciCommand::Quit => "quit",
            UciCommand::Display => "d",
            UciCommand::Eval => "eval",
            UciCommand::Bench => "bench",
        }
    }

    /// The command for a word, or None if the word is not a command.
    /// Unknown words must be ignored, never treated as errors.
    pub fn from_token(token: &str) -> Option<Self> {
        match token {
            "uci" => Some(UciCommand::Uci),
            "debug" => Some(UciCommand::Debug),
            "isready" => Some(UciCommand::IsReady),
            "setoption" => Some(UciCommand::SetOption),
            "register" => Some(UciCommand::Register),
            "ucinewgame" => Some(UciCommand::UciNewGame),
            "position" => Some(UciCommand::Position),
            "go" => Some(UciCommand::Go),
            "stop" => Some(UciCommand::Stop),
            "ponderhit" => Some(UciCommand::PonderHit),
            "quit" => Some(UciCommand::Quit),
            "d" => Some(UciCommand::Display),
            "eval" => Some(UciCommand::Eval),
            "bench" => Some(UciCommand::Bench),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [UciCommand; 14] = [
        UciCommand::Uci,
        UciCommand::Debug,
        UciCommand::IsReady,
        UciCommand::SetOption,
        UciCommand::Register,
        UciCommand::UciNewGame,
        UciCommand::Position,
        UciCommand::Go,
        UciCommand::Stop,
        UciCommand::PonderHit,
        UciCommand::Quit,
        UciCommand::Display,
        UciCommand::Eval,
        UciCommand::Bench,
    ];

    #[test]
    fn round_trip() {
        for command in ALL {
            assert_eq!(UciCommand::from_token(command.as_str()), Some(command));
        }
    }

    #[test]
    fn unknown_words_are_not_commands() {
        for word in ["", "UCI", "Go", "joho", "moves", "startpos", "bestmove"] {
            assert_eq!(UciCommand::from_token(word), None, "{word}");
        }
    }
}
