#[derive(PartialEq)]
pub struct Score(u8);
impl Score {
    pub fn new(value: u8) -> Self {
        Self(value)
    }
}

pub fn score(card: Card) -> Score {
    card.score()
}

pub enum Card {
    Deuce
}
impl Card {
    pub fn score(&self) -> Score {
        match self {
            Self::Deuce => Score::new(2)
        }
    }
}