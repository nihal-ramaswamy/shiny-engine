use crate::game::position::Position;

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
}
