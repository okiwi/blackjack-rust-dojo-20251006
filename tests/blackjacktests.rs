use blackjack_rust::{score, Scorable, standard_score, Card, Exclamation, Score};


#[test]
fn test_deuce_return_score_two() {
    let res = Card::Deuce.score();
    assert!(res == Score::new(2));
}

#[test]
fn test_double_deuce_score_four() {
    let res = [Card::Deuce, Card::Deuce].score();
    assert!(res == Score::new(4));
}

#[test]
fn test_ten_ace_scores_blackjack() {
    let res = [Card::Ten, Card::Ace].score();
    assert!(res.exclamation() == Exclamation::Blackjack);
}



#[test]
fn test_ace_ace_scores_bust() {
    let res = [Card::Ten, Card::Ten, Card::Deuce].score();
    assert!(res.exclamation() == Exclamation::Bust);
}

#[test]
fn test_ten_ten_ace_ace_scores_bust() {
    let res = [Card::Ten, Card::Ten, Card::Ace, Card::Ace].score();
    assert!(res.value() == 22);
    assert!(res.exclamation() == Exclamation::Bust);
}

#[test]
fn test_ten_ten_ace_scores_blackjack() {
    let res = [Card::Ten, Card::Ten, Card::Ace].score();
    assert!(res.value() == 21);
    assert!(res.exclamation() == Exclamation::Blackjack);
}