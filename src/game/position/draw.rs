use crate::{dto::game_state::GameState, game::position::Position};

impl Position {
    pub fn is_threefold_repetition(&self) -> bool {
        let window = self.halfmoves.min(self.plies_from_null) as usize + 1;
        let start = self.history.len().saturating_sub(window);
        self.history[start..]
            .iter()
            .filter(|h| **h == self.hash)
            .count()
            >= 3
    }

    /// In search, we need to check if the hash has occured twice
    pub fn is_threefold_repetition_in_search(&self, root_index: usize) -> bool {
        let window = self.halfmoves.min(self.plies_from_null) as usize + 1;
        let start = self.history.len().saturating_sub(window);
        let last = self.history.len() - 1; // the current position itself

        let mut count = 0;
        for i in start..last {
            if self.history[i] == self.hash {
                if i > root_index {
                    return true; // earlier occurrence inside the search tree
                }
                count += 1; // earlier occurrence at or before the root
            }
        }
        count >= 2 // 2 earlier + current = a real threefold
    }

    pub fn is_insufficient_material(&self) -> bool {
        let heavy = self.w_pawns.board
            | self.b_pawns.board
            | self.w_rook.board
            | self.b_rook.board
            | self.w_queen.board
            | self.b_queen.board;
        if heavy != 0 {
            return false;
        }

        let knights = (self.w_knight.board | self.b_knight.board).count_ones();
        let bishops = self.w_bishop.board | self.b_bishop.board;

        // K vs K, or K + one minor piece vs K
        if knights + bishops.count_ones() <= 1 {
            return true;
        }

        // only bishops, all on the same colour square
        const LIGHT_SQUARES: u64 = 0x55AA_55AA_55AA_55AA;
        knights == 0 && (bishops & LIGHT_SQUARES == 0 || bishops & !LIGHT_SQUARES == 0)
    }

    pub fn get_game_state(&mut self) -> GameState {
        if self.is_insufficient_material() {
            return GameState::INSUFFICIENTMATERIAL;
        }

        if self.is_threefold_repetition() {
            return GameState::THREEFOLDREPITITION;
        }

        let moves = self.get_legal_moves();
        if self.in_check() && moves.is_empty() {
            return GameState::CHECKMATE;
        }

        if self.halfmoves >= 100 {
            return GameState::FIFTYMOVERULE;
        }
        if moves.is_empty() {
            return GameState::STALEMATE;
        }

        GameState::ONGOING
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(fen: &str) -> GameState {
        Position::from_fen(fen).expect("valid fen").get_game_state()
    }

    fn play(pos: &mut Position, moves: &[&str]) {
        for uci in moves {
            let mv = pos
                .get_legal_moves()
                .into_iter()
                .find(|m| m.to_uci().as_deref() == Some(*uci))
                .unwrap_or_else(|| panic!("{uci} is not legal"));
            pos.make_move(mv, false);
        }
    }

    #[test]
    fn start_position_is_ongoing() {
        assert_eq!(Position::default().get_game_state(), GameState::ONGOING);
    }

    #[test]
    fn detects_checkmate_for_either_side() {
        // Fool's mate: White is mated
        assert_eq!(
            state("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3"),
            GameState::CHECKMATE
        );
        // Black is mated by Qh5
        assert_eq!(
            state("rnbqkbnr/ppppp2p/5p2/6pQ/4P3/8/PPPP1PPP/RNB1KBNR b KQkq - 1 3"),
            GameState::CHECKMATE
        );
    }

    #[test]
    fn detects_stalemate() {
        assert_eq!(
            state("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1"),
            GameState::STALEMATE
        );
    }

    #[test]
    fn detects_insufficient_material() {
        assert_eq!(
            state("8/8/8/4k3/8/8/8/4K3 w - - 0 1"),
            GameState::INSUFFICIENTMATERIAL
        );
    }

    #[test]
    fn detects_fifty_move_rule() {
        assert_eq!(
            state("8/8/8/4k3/8/8/4P3/4K3 w - - 100 80"),
            GameState::FIFTYMOVERULE
        );
        assert_eq!(
            state("8/8/8/4k3/8/8/4P3/4K3 w - - 99 80"),
            GameState::ONGOING
        );
    }

    #[test]
    fn checkmate_beats_the_fifty_move_rule() {
        assert_eq!(
            state("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 100 60"),
            GameState::CHECKMATE
        );
    }

    #[test]
    fn detects_threefold_repetition_but_not_twofold() {
        let shuffle = ["g1f3", "g8f6", "f3g1", "f6g8"];
        let mut pos = Position::default();

        play(&mut pos, &shuffle);
        assert_eq!(pos.get_game_state(), GameState::ONGOING, "twofold");

        play(&mut pos, &shuffle);
        assert_eq!(pos.get_game_state(), GameState::THREEFOLDREPITITION);
    }
}
