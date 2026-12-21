use std::{
    fmt,
    ops::{Deref, DerefMut},
};

use crate::dto::moves::Move;

/// Room for every move of any position (the most legal moves known in a position is 218).
pub const MAX_MOVES: usize = 256;

/// A list of moves stored inline (on the stack), so generating moves never allocates.
/// Derefs to `[Move]`, so it can be used like a slice: `len()`, `iter()`, `first()`,
/// `contains()`, indexing, sorting, ...
#[derive(Clone, Copy)]
pub struct MoveList {
    pub moves: [Move; MAX_MOVES],
    pub len: usize,
}

impl MoveList {
    pub fn new() -> Self {
        MoveList {
            moves: [Move::default(); MAX_MOVES],
            len: 0,
        }
    }

    /// Appends a move. Panics if the list is full, which no chess position can cause.
    pub fn push(&mut self, mv: Move) {
        self.moves[self.len] = mv;
        self.len += 1;
    }

    /// Inserts a move at `index`, shifting every move after it one place to the right
    /// (like `Vec::insert`). `index == len()` appends.
    /// Panics if `index > len()` or the list is full.
    pub fn insert(&mut self, index: usize, mv: Move) {
        assert!(
            index <= self.len,
            "insert index {index} out of bounds (len {})",
            self.len
        );
        assert!(self.len < MAX_MOVES, "move list is full");
        self.moves.copy_within(index..self.len, index + 1);
        self.moves[index] = mv;
        self.len += 1;
    }

    /// Keeps only the moves for which `keep` returns true, in their original order.
    pub fn retain(&mut self, mut keep: impl FnMut(Move) -> bool) {
        let mut kept = 0;
        for i in 0..self.len {
            let mv = self.moves[i];
            if keep(mv) {
                self.moves[kept] = mv;
                kept += 1;
            }
        }
        self.len = kept;
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    pub fn as_slice(&self) -> &[Move] {
        &self.moves[..self.len]
    }

    pub fn as_mut_slice(&mut self) -> &mut [Move] {
        &mut self.moves[..self.len]
    }
}

impl Default for MoveList {
    fn default() -> Self {
        MoveList::new()
    }
}

impl Deref for MoveList {
    type Target = [Move];

    fn deref(&self) -> &[Move] {
        self.as_slice()
    }
}

impl DerefMut for MoveList {
    fn deref_mut(&mut self) -> &mut [Move] {
        self.as_mut_slice()
    }
}

impl PartialEq for MoveList {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl Eq for MoveList {}

impl fmt::Debug for MoveList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.as_slice()).finish()
    }
}

impl FromIterator<Move> for MoveList {
    fn from_iter<I: IntoIterator<Item = Move>>(iter: I) -> Self {
        let mut list = MoveList::new();
        for mv in iter {
            list.push(mv);
        }
        list
    }
}

/// `for mv in &list` borrows the moves
impl<'a> IntoIterator for &'a MoveList {
    type Item = &'a Move;
    type IntoIter = std::slice::Iter<'a, Move>;

    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}

/// `for mv in list` gives the moves by value
impl IntoIterator for MoveList {
    type Item = Move;
    type IntoIter = IntoIter;

    fn into_iter(self) -> IntoIter {
        IntoIter {
            list: self,
            next: 0,
        }
    }
}

pub struct IntoIter {
    list: MoveList,
    next: usize,
}

impl Iterator for IntoIter {
    type Item = Move;

    fn next(&mut self) -> Option<Move> {
        let mv = self.list.as_slice().get(self.next).copied()?;
        self.next += 1;
        Some(mv)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.list.len - self.next;
        (left, Some(left))
    }
}

impl ExactSizeIterator for IntoIter {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dto::{move_flag::MoveFlag, square::SquareValue};

    /// A distinct move for each n < 64: from square n to square (n + 1) % 64.
    fn mv(n: u16) -> Move {
        let n = (n % 64) as u8;
        Move::new(
            SquareValue::to_square(n).get_square(),
            SquareValue::to_square((n + 1) % 64).get_square(),
            MoveFlag::QuietMove,
        )
    }

    fn moves(ns: &[u16]) -> Vec<Move> {
        ns.iter().map(|&n| mv(n)).collect()
    }

    fn list(ns: &[u16]) -> MoveList {
        moves(ns).into_iter().collect()
    }

    fn from_index(m: Move) -> u8 {
        SquareValue::new(m.get_from_sq()).value
    }

    #[test]
    fn starts_empty() {
        let l = MoveList::new();
        assert!(l.is_empty());
        assert_eq!(l.len(), 0);
        assert_eq!(l.first(), None);
        assert_eq!(MoveList::default(), l);
    }

    #[test]
    fn push_and_slice_access() {
        let mut l = MoveList::new();
        l.push(mv(5));
        l.push(mv(7));
        assert_eq!(l.len(), 2);
        assert_eq!(l[1], mv(7));
        assert_eq!(l.as_slice(), &moves(&[5, 7])[..]);
        assert!(l.contains(&mv(5)));
        assert!(
            !l.contains(&Move::default()),
            "unused slots are not part of the list"
        );
    }

    #[test]
    fn insert_at_front_middle_and_end() {
        let mut l = list(&[1, 2, 3]);
        l.insert(0, mv(9));
        assert_eq!(l.as_slice(), &moves(&[9, 1, 2, 3])[..]);
        l.insert(2, mv(8));
        assert_eq!(l.as_slice(), &moves(&[9, 1, 8, 2, 3])[..]);
        l.insert(l.len(), mv(7));
        assert_eq!(l.as_slice(), &moves(&[9, 1, 8, 2, 3, 7])[..]);
    }

    #[test]
    fn insert_into_empty_list() {
        let mut l = MoveList::new();
        l.insert(0, mv(4));
        assert_eq!(l.as_slice(), &moves(&[4])[..]);
    }

    #[test]
    fn insert_fills_the_last_slot() {
        let mut l: MoveList = (0..MAX_MOVES as u16 - 1).map(mv).collect();
        l.insert(0, mv(63));
        assert_eq!(l.len(), MAX_MOVES);
        assert_eq!(l[0], mv(63));
        assert_eq!(l[MAX_MOVES - 1], mv(MAX_MOVES as u16 - 2));
    }

    #[test]
    #[should_panic(expected = "out of bounds")]
    fn insert_past_the_end_panics() {
        let mut l = list(&[1, 2]);
        l.insert(3, mv(5));
    }

    #[test]
    #[should_panic(expected = "full")]
    fn insert_into_full_list_panics() {
        let mut l: MoveList = (0..MAX_MOVES as u16).map(mv).collect();
        l.insert(0, mv(1));
    }

    #[test]
    fn retain_keeps_order() {
        let mut l = list(&[1, 2, 3, 4, 5, 6]);
        l.retain(|m| from_index(m).is_multiple_of(2));
        assert_eq!(l.as_slice(), &moves(&[2, 4, 6])[..]);
        l.retain(|_| false);
        assert!(l.is_empty());
    }

    #[test]
    fn iterating_by_value_and_by_reference() {
        let l = list(&[9, 8, 7]);
        let by_ref: Vec<Move> = (&l).into_iter().copied().collect();
        let by_value: Vec<Move> = l.into_iter().collect();
        assert_eq!(by_ref, moves(&[9, 8, 7]));
        assert_eq!(by_value, moves(&[9, 8, 7]));
        assert_eq!(l.into_iter().len(), 3);
    }

    #[test]
    fn equality_ignores_unused_slots() {
        let mut a = list(&[1, 2, 3]);
        a.retain(|m| from_index(m) != 3); // the old third move is still in the array
        assert_eq!(a, list(&[1, 2]));
        a.clear();
        assert_eq!(a, MoveList::new());
    }

    #[test]
    fn holds_max_moves() {
        let l: MoveList = (0..MAX_MOVES as u16).map(mv).collect();
        assert_eq!(l.len(), MAX_MOVES);
    }

    #[test]
    #[should_panic]
    fn overflow_panics() {
        let _: MoveList = (0..=MAX_MOVES as u16).map(mv).collect();
    }
}
