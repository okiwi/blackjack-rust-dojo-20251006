#[derive(PartialEq)]
pub struct Score(u8);
impl Score {
    pub fn new(value: u8) -> Self {
        Self(value)
    }
    pub fn exclamation(&self) -> &str {
        match self.0 {
            21 => "Blackjack!",
            22.. => "Bust!",
            _ => "score"
        }
    }
}

impl std::iter::Sum for Score{
    fn sum<I>(scores: I) -> Self where I: Iterator::<Item = Score> {
        let score = scores.map(|score|score.0).sum();
        return Score(score);
    }
}

pub fn score(card: Card) -> Score {
    card.score()
}

pub fn scores(cards: &[Card]) -> Score {
    cards.iter().map(|card|card.score()).sum()
}

pub enum Card {
    Deuce, Ten, Ace11
}
impl Card {
    pub fn score(&self) -> Score {
        match self {
            Self::Deuce => Score::new(2),
            Self::Ten => Score::new(10),
            Self::Ace11 => Score::new(11),
        }
    }
}