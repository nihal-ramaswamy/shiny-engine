#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum File {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,

    FileNone,
}

impl File {
    pub fn get_file_value(&self) -> u64 {
        match self {
            File::A => 0x0101010101010101,
            File::B => File::A.get_file_value() << 1,
            File::C => File::A.get_file_value() << 2,
            File::D => File::A.get_file_value() << 3,
            File::E => File::A.get_file_value() << 4,
            File::F => File::A.get_file_value() << 5,
            File::G => File::A.get_file_value() << 6,
            File::H => File::A.get_file_value() << 7,
            File::FileNone => 0,
        }
    }

    pub fn get_file_number(&self) -> i8 {
        match self {
            File::A => 1,
            File::B => 2,
            File::C => 3,
            File::D => 4,
            File::E => 5,
            File::F => 6,
            File::G => 7,
            File::H => 8,
            File::FileNone => 0,
        }
    }
}
