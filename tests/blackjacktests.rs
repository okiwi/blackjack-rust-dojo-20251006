use blackjack_rust::{score, Score, Card};


#[test]
fn test_deuce_return_score_two() {
    let res = score(Card::Deuce);
    assert!(res == Score::new(2));
}