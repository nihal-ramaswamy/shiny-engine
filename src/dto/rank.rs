#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Rank {
    Rank1,
    Rank2,
    Rank3,
    Rank4,
    Rank5,
    Rank6,
    Rank7,
    Rank8,
}

impl Rank {
    pub const fn get_rank_value(&self) -> u64 {
        match self {
            Rank::Rank1 => 0x00000000000000FF,
            Rank::Rank2 => 0x000000000000FF00,
            Rank::Rank3 => 0x0000000000FF0000,
            Rank::Rank4 => 0x00000000FF000000,
            Rank::Rank5 => 0x000000FF00000000,
            Rank::Rank6 => 0x0000FF0000000000,
            Rank::Rank7 => 0x00FF000000000000,
            Rank::Rank8 => 0xFF00000000000000,
        }
    }

    /// Rank from a 0-based index (0 = Rank1 … 7 = Rank8).
    pub const fn from_index(index: u8) -> Rank {
        match index {
            0 => Rank::Rank1,
            1 => Rank::Rank2,
            2 => Rank::Rank3,
            3 => Rank::Rank4,
            4 => Rank::Rank5,
            5 => Rank::Rank6,
            6 => Rank::Rank7,
            7 => Rank::Rank8,
            _ => panic!("rank index out of range"),
        }
    }

    /// Rank of a square index (0 = a1 … 63 = h8).
    pub const fn from_square(square: u8) -> Rank {
        Rank::from_index(square / 8)
    }

    /// Rank digit, '1' … '8'.
    pub fn to_char(&self) -> char {
        match self {
            Rank::Rank1 => '1',
            Rank::Rank2 => '2',
            Rank::Rank3 => '3',
            Rank::Rank4 => '4',
            Rank::Rank5 => '5',
            Rank::Rank6 => '6',
            Rank::Rank7 => '7',
            Rank::Rank8 => '8',
        }
    }

    /// Rank from its rank digit, e.g. '5' -> Rank::Rank5.
    /// Returns `None` for any other character.
    pub fn from_char(c: char) -> Option<Rank> {
        match c {
            '1' => Some(Rank::Rank1),
            '2' => Some(Rank::Rank2),
            '3' => Some(Rank::Rank3),
            '4' => Some(Rank::Rank4),
            '5' => Some(Rank::Rank5),
            '6' => Some(Rank::Rank6),
            '7' => Some(Rank::Rank7),
            '8' => Some(Rank::Rank8),
            _ => None,
        }
    }

    /// Rank digit from a 0-based rank index (0 = Rank1 … 7 = Rank8), e.g. 4 -> '5'.
    /// Panics if `index` is greater than 7.
    pub fn index_to_name(index: u8) -> char {
        match index {
            0 => '1',
            1 => '2',
            2 => '3',
            3 => '4',
            4 => '5',
            5 => '6',
            6 => '7',
            7 => '8',
            _ => panic!("rank index out of range: {index}"),
        }
    }

    /// 0-based rank index (0 = Rank1 … 7 = Rank8) from its rank digit, e.g. '5' -> Some(4).
    /// Returns `None` for any other character.
    pub fn name_to_index(c: char) -> Option<u8> {
        match c {
            '1' => Some(0),
            '2' => Some(1),
            '3' => Some(2),
            '4' => Some(3),
            '5' => Some(4),
            '6' => Some(5),
            '7' => Some(6),
            '8' => Some(7),
            _ => None,
        }
    }

    pub const fn is_edge(rank: Rank) -> bool {
        matches!(rank, Rank::Rank1 | Rank::Rank8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RANKS: [Rank; 8] = [
        Rank::Rank1,
        Rank::Rank2,
        Rank::Rank3,
        Rank::Rank4,
        Rank::Rank5,
        Rank::Rank6,
        Rank::Rank7,
        Rank::Rank8,
    ];

    #[test]
    fn rank_masks() {
        for (i, rank) in RANKS.iter().enumerate() {
            assert_eq!(rank.get_rank_value(), 0xFF << (8 * i), "{rank:?}");
        }
    }

    #[test]
    fn rank_chars() {
        let chars: String = RANKS.iter().map(|rank| rank.to_char()).collect();
        assert_eq!(chars, "12345678");
    }

    #[test]
    fn rank_name_conversions() {
        for (i, rank) in RANKS.iter().enumerate() {
            let c = rank.to_char();
            assert_eq!(Rank::from_char(c), Some(*rank));
            assert_eq!(Rank::index_to_name(i as u8), c);
            assert_eq!(Rank::name_to_index(c), Some(i as u8));
        }
        for c in ['0', '9', 'a', '-'] {
            assert_eq!(Rank::from_char(c), None, "{c:?}");
            assert_eq!(Rank::name_to_index(c), None, "{c:?}");
        }
    }

    #[test]
    #[should_panic]
    fn rank_index_out_of_range_panics() {
        Rank::index_to_name(8);
    }
}

#[cfg(test)]
mod helper_tests {
    use super::*;

    #[test]
    fn only_first_and_eighth_are_edges() {
        for (index, rank) in (0..8u8).map(|i| (i, Rank::from_index(i))) {
            assert_eq!(Rank::is_edge(rank), index == 0 || index == 7, "{rank:?}");
        }
    }

    #[test]
    fn from_index_in_order() {
        let expected = [
            Rank::Rank1,
            Rank::Rank2,
            Rank::Rank3,
            Rank::Rank4,
            Rank::Rank5,
            Rank::Rank6,
            Rank::Rank7,
            Rank::Rank8,
        ];
        for (index, rank) in expected.into_iter().enumerate() {
            assert_eq!(Rank::from_index(index as u8), rank);
        }
    }

    #[test]
    fn from_square_every_square() {
        for square in 0..64u8 {
            assert_eq!(
                Rank::from_square(square),
                Rank::from_index(square / 8),
                "{square}"
            );
        }
        assert_eq!(Rank::from_square(0), Rank::Rank1); // a1
        assert_eq!(Rank::from_square(28), Rank::Rank4); // e4
        assert_eq!(Rank::from_square(63), Rank::Rank8); // h8
    }

    #[test]
    #[should_panic(expected = "rank index out of range")]
    fn from_index_out_of_range_panics() {
        Rank::from_index(8);
    }
}
