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
    RankNone,
}

impl Rank {
    pub fn get_rank_value(&self) -> u64 {
        match self {
            Rank::Rank1 => 0xFF,
            Rank::Rank2 => Rank::Rank1.get_rank_value() << 8,
            Rank::Rank3 => Rank::Rank1.get_rank_value() << 16,
            Rank::Rank4 => Rank::Rank1.get_rank_value() << 24,
            Rank::Rank5 => Rank::Rank1.get_rank_value() << 32,
            Rank::Rank6 => Rank::Rank1.get_rank_value() << 40,
            Rank::Rank7 => Rank::Rank1.get_rank_value() << 48,
            Rank::Rank8 => Rank::Rank1.get_rank_value() << 56,
            Rank::RankNone => 0,
        }
    }

    pub fn get_rank_number(&self) -> i8 {
        match self {
            Rank::Rank1 => 1,
            Rank::Rank2 => 2,
            Rank::Rank3 => 3,
            Rank::Rank4 => 4,
            Rank::Rank5 => 5,
            Rank::Rank6 => 6,
            Rank::Rank7 => 7,
            Rank::Rank8 => 8,
            Rank::RankNone => 0,
        }
    }
}
