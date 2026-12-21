pub struct DataPoints {
    pub fen: String,
    pub score: i32,
}

impl DataPoints {
    pub fn new(fen: String, score: i32) -> Self {
        DataPoints { fen, score }
    }
}
