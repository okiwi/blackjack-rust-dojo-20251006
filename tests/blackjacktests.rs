use blackjack_rust::{score, scores, Score, Card};


#[test]
fn test_deuce_return_score_two() {
    let res = score(Card::Deuce);
    assert!(res == Score::new(2));
}

#[test]
fn test_double_deuce_score_four() {
    let res = scores(&[Card::Deuce, Card::Deuce]);
    assert!(res == Score::new(4));
}

#[test]
fn test_ten_ace_scores_blackjack() {
    let res = scores(&[Card::Ten, Card::Ace11]);
    assert!(res.exclamation() == "Blackjack!");
}