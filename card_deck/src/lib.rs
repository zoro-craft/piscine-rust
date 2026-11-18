use rand::Rng;

#[derive(Debug, PartialEq)]
pub enum Suit {
    Heart,
    Diamond,
    Spade,
    Club,
}
#[derive(Debug, PartialEq)]
pub enum Rank {
    Ace,
    King,
    Queen,
    Jack,
    Number(u8),
}

impl Suit {
    pub fn random() -> Suit {
        let rng = rand::thread_rng().gen_range(1..=4);
        Suit::translate(rng)
    }

    pub fn translate(value: u8) -> Suit {
        match value {
            1 => Suit::Heart,
            2 => Suit::Diamond,
            3 => Suit::Spade,
            4 => Self::Club,
            _ => panic!("invalid suit"),
        }
    }
}

impl Rank {
    pub fn random() -> Rank {
        let rng = rand::thread_rng().gen_range(1..=13);
        Rank::translate(rng)
    }

    pub fn translate(value: u8) -> Rank {
        match value {
            1 => Rank::Ace,
            2 => Rank::Number(2),
            3 => Rank::Number(2),
            4 => Rank::Number(2),
            5 => Rank::Number(2),
            6 => Rank::Number(2),
            7 => Rank::Number(2),
            8 => Rank::Number(2),
            9 => Rank::Number(2),
            10 => Rank::Number(2),
            11 => Rank::Jack,
            12 => Rank::Queen,
            13 => Rank::King,
            _ => panic!("invalid rank"),
        }
    }
}
#[derive(Debug, PartialEq)]

pub struct Card {
    pub suit: Suit,
    pub rank: Rank,
}

pub fn winner_card(card: &Card) -> bool {
    if card.suit == Suit::Spade && card.rank == Rank::Ace {
        return true;
    }
    return false;
}
