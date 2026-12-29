use rand::{seq::SliceRandom};

#[derive(Debug)]

struct Deck {
    cards: Vec<String>,
}
impl Deck {
    fn new() -> Self {
        //List of Suits
        let suits = ["Hearts", "Diamonds", "Clubs", "Spades"];
        //List of Values
        let values = ["2", "3", "4", "5", "6", "7", "8", "9", "10", "Jack", "Queen", "King", "Ace"];
        let mut cards =vec![];
        //Double For loop
        for suit in suits {
            for value in values {
                let card = format!("{} of {}", value, suit);
                cards.push(card);
            }
        }
        Deck {cards} //Implicit Return
    }
    fn shuffle(&mut self) {
        let mut rng = rand::rng();
        self.cards.shuffle(&mut rng);
    }
    fn deal(&mut self, num_cards: usize) -> Vec<String> {
        self.cards.split_off(
            self.cards.len() - num_cards)
}
}
fn main() {
    let mut deck = Deck::new();
    deck.shuffle();
    let cards = deck.deal(5);
    println!("Here's your hand: {:#?}", cards);
    println!("Here's your deck: {:#?}", deck);
    // println!("{deck:#?}");



    // if let (player_one, player_two) =
    //     (deck.deal(5), deck.deal(5)) {
    //     println!("Player 1's hand: {:#?}", player_one);
    //     println!("Player 2's hand: {:#?}", player_two);
    }



