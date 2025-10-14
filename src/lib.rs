use std::{fmt::Display, ops::Add};

#[derive(PartialEq, Copy, Clone)]
pub enum Exclamation {
    Blackjack,
    Bust,
    Score,
}

impl Display for Exclamation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let repr = match self {
            Self::Blackjack => "Blackjack!",
            Self::Bust => "Bust!",
            Self::Score => "score",
        };

        write!(f, "{repr}")
    }
}

#[derive(PartialEq, Copy, Clone)]
pub struct Score(u8); // XXX u8 is appropriate ?
impl Score {
    pub fn new(value: u8) -> Self {
        Self(value)
    }
    pub fn exclamation(&self) -> Exclamation {
        match self.0 {
            21 => Exclamation::Blackjack,
            22.. => Exclamation::Bust,
            _ => Exclamation::Score,
        }
    }

    pub fn value(&self) -> u8 {
        self.0
    }
}

impl Add for Score {
    type Output = Score;

    fn add(self, rhs: Self) -> Self::Output {
        Score(self.0 + rhs.0)
    }
}

impl std::iter::Sum for Score {
    fn sum<I>(mut scores: I) -> Self
    where
        I: Iterator<Item = Score>,
    {
        if let Some(mut score) = scores.next() {
            for n in scores {
                score = score + n;
            }
            score
        } else {
            Score(0)
        }
    }
}

/// Get the standard score of a card (i.e 11 for an Ace)
pub fn standard_score<C: AsRef<Card>>(card: C) -> Score {
    card.as_ref().standard_score()
}

/// Get the true score of a list of cards (Ace can be downgraded to 1)
pub fn score(cards: &[Card]) -> Score {
    let mut scores = cards
        .iter()
        .map(|card| card.standard_score())
        .collect::<Vec<Score>>();

    loop {
        let score: Score = scores.iter().cloned().sum();

        if score.0 > 21 {
            // we need to flip a 11 as a 1
            if let Some(pos) = scores.iter().position(|c| c.0 == 11) {
                scores[pos] = Score::new(1);
            } else {
                // no 11 to flip
                return score;
            }
        } else {
            // we have no issue here
            return score;
        }
    }
}

/// Automatically produce the code for the cards
macro_rules! build_cards {
    ( $($kind:ident => $value: expr),* ) => {

        pub enum Card {
            $($kind),*
        }

        impl Card {
            pub fn standard_score(&self) -> Score {
                match self {
                    $(
                        Self::$kind => Score::new($value)
                    ),*
                }
            }
        }
    };
}

build_cards! {
    Deuce => 2,
    Three => 3,
    Four => 4,
    Five => 5,
    Six => 6,
    Seven => 7,
    Height => 8,
    Nine => 9,
    Ten => 10,
    Jack => 10,
    Queen => 10,
    King => 10,
    Ace => 11 // However it can be 1
}

impl AsRef<Card> for Card {
    fn as_ref(&self) -> &Card {
        self
    }
}

pub trait Scorable {
    fn score(&self) -> Score;
}

impl Scorable for Card {
    fn score(&self) -> Score {
        standard_score(self)
    }
}

impl Scorable for &[Card] {
    fn score(&self) -> Score {
        score(self)
    }
}

impl<const N: usize> Scorable for [Card; N] {
    fn score(&self) -> Score {
        score(self)
    }
}
