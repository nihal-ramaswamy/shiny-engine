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
}

impl File {
    pub const fn get_file_value(&self) -> u64 {
        match self {
            File::A => 0x0101010101010101,
            File::B => 0x0202020202020202,
            File::C => 0x0404040404040404,
            File::D => 0x0808080808080808,
            File::E => 0x1010101010101010,
            File::F => 0x2020202020202020,
            File::G => 0x4040404040404040,
            File::H => 0x8080808080808080,
        }
    }

    pub fn get_all_files() -> [Self; 8] {
        [
            File::A,
            File::B,
            File::C,
            File::D,
            File::E,
            File::F,
            File::G,
            File::H,
        ]
    }

    /// File from a 0-based index (0 = A … 7 = H).
    pub const fn from_index(index: u8) -> File {
        match index {
            0 => File::A,
            1 => File::B,
            2 => File::C,
            3 => File::D,
            4 => File::E,
            5 => File::F,
            6 => File::G,
            7 => File::H,
            _ => panic!("file index out of range"),
        }
    }

    /// File of a square index (0 = a1 … 63 = h8).
    pub const fn from_square(square: u8) -> File {
        File::from_index(square % 8)
    }

    pub fn to_index(&self) -> u8 {
        match self {
            File::A => 1,
            File::B => 2,
            File::C => 3,
            File::D => 4,
            File::E => 5,
            File::F => 6,
            File::G => 7,
            File::H => 8,
        }
    }

    /// Lowercase file letter, 'a' … 'h'.
    pub fn to_char(&self) -> char {
        match self {
            File::A => 'a',
            File::B => 'b',
            File::C => 'c',
            File::D => 'd',
            File::E => 'e',
            File::F => 'f',
            File::G => 'g',
            File::H => 'h',
        }
    }

    /// File from its file letter, e.g. 'e' -> File::E.
    /// Returns `None` for any other character.
    pub fn from_char(c: char) -> Option<File> {
        match c {
            'a' => Some(File::A),
            'b' => Some(File::B),
            'c' => Some(File::C),
            'd' => Some(File::D),
            'e' => Some(File::E),
            'f' => Some(File::F),
            'g' => Some(File::G),
            'h' => Some(File::H),
            _ => None,
        }
    }

    /// File letter from a 0-based file index (0 = A … 7 = H), e.g. 4 -> 'e'.
    /// Panics if `index` is greater than 7.
    pub fn index_to_name(index: u8) -> char {
        match index {
            0 => 'a',
            1 => 'b',
            2 => 'c',
            3 => 'd',
            4 => 'e',
            5 => 'f',
            6 => 'g',
            7 => 'h',
            _ => panic!("file index out of range: {index}"),
        }
    }

    /// 0-based file index (0 = A … 7 = H) from its file letter, e.g. 'e' -> Some(4).
    /// Returns `None` for any other character.
    pub fn name_to_index(c: char) -> Option<u8> {
        match c {
            'a' => Some(0),
            'b' => Some(1),
            'c' => Some(2),
            'd' => Some(3),
            'e' => Some(4),
            'f' => Some(5),
            'g' => Some(6),
            'h' => Some(7),
            _ => None,
        }
    }

    pub const fn is_edge(file: File) -> bool {
        matches!(file, File::A | File::H)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: [File; 8] = [
        File::A,
        File::B,
        File::C,
        File::D,
        File::E,
        File::F,
        File::G,
        File::H,
    ];

    #[test]
    fn file_masks() {
        for (i, file) in FILES.iter().enumerate() {
            assert_eq!(file.get_file_value(), 0x0101010101010101 << i, "{file:?}");
        }
    }

    #[test]
    fn file_chars() {
        let chars: String = FILES.iter().map(|file| file.to_char()).collect();
        assert_eq!(chars, "abcdefgh");
    }

    #[test]
    fn file_name_conversions() {
        for (i, file) in FILES.iter().enumerate() {
            let c = file.to_char();
            assert_eq!(File::from_char(c), Some(*file));
            assert_eq!(File::index_to_name(i as u8), c);
            assert_eq!(File::name_to_index(c), Some(i as u8));
        }
        for c in ['A', 'i', '0', '9', '-'] {
            assert_eq!(File::from_char(c), None, "{c:?}");
            assert_eq!(File::name_to_index(c), None, "{c:?}");
        }
    }

    #[test]
    #[should_panic]
    fn file_index_out_of_range_panics() {
        File::index_to_name(8);
    }
}

#[cfg(test)]
mod helper_tests {
    use super::*;

    #[test]
    fn only_a_and_h_are_edges() {
        for (index, file) in (0..8u8).map(|i| (i, File::from_index(i))) {
            assert_eq!(File::is_edge(file), index == 0 || index == 7, "{file:?}");
        }
    }

    #[test]
    fn from_index_in_order() {
        let expected = [
            File::A,
            File::B,
            File::C,
            File::D,
            File::E,
            File::F,
            File::G,
            File::H,
        ];
        for (index, file) in expected.into_iter().enumerate() {
            assert_eq!(File::from_index(index as u8), file);
        }
    }

    #[test]
    fn from_square_every_square() {
        for square in 0..64u8 {
            assert_eq!(
                File::from_square(square),
                File::from_index(square % 8),
                "{square}"
            );
        }
        assert_eq!(File::from_square(0), File::A); // a1
        assert_eq!(File::from_square(28), File::E); // e4
        assert_eq!(File::from_square(63), File::H); // h8
    }

    #[test]
    #[should_panic(expected = "file index out of range")]
    fn from_index_out_of_range_panics() {
        File::from_index(8);
    }
}
