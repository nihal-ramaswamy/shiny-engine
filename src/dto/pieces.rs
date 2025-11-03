pub trait Piece {
    /*
     * Pseudo-legal moves are moves that are valid from the current position
     * but are not legal moves because they might leave the king in check.
     * */
    fn get_pseudo_legal_moves(&self, board: &Board) -> Vec<Move>;
}
