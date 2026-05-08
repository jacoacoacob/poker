use std::fmt::Display;

#[derive(Clone, Debug, PartialEq)]
pub enum CardSuit {
    Clubs,
    Diamonds,
    Hearts,
    Spades,
}

impl Display for CardSuit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Self::Clubs => {
                if f.alternate() {
                    "Clubs"
                } else {
                    "♣"
                }
            }
            Self::Diamonds => {
                if f.alternate() {
                    "Diamonds"
                } else {
                    "♦"
                }
            }
            Self::Hearts => {
                if f.alternate() {
                    "Hearts"
                } else {
                    "♥"
                }
            }
            Self::Spades => {
                if f.alternate() {
                    "Spades"
                } else {
                    "♠"
                }
            }
        };

        write!(f, "{}", value)
    }
}

pub const CARD_SUITS: &[CardSuit] = &[
    CardSuit::Clubs,
    CardSuit::Diamonds,
    CardSuit::Hearts,
    CardSuit::Spades,
];

#[derive(Clone, Debug, PartialEq, PartialOrd)]
pub enum CardValue {
    Two = 1,
    Three = 2,
    Four = 3,
    Five = 4,
    Six = 5,
    Seven = 6,
    Eight = 7,
    Nine = 8,
    Ten = 9,
    Jack = 10,
    Queen = 11,
    King = 12,
    Ace = 13,
}

impl Display for CardValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value = match self {
            Self::Ace => "A",
            Self::King => "K",
            Self::Queen => "Q",
            Self::Jack => "J",
            Self::Ten => "T",
            Self::Nine => "9",
            Self::Eight => "8",
            Self::Seven => "7",
            Self::Six => "6",
            Self::Five => "5",
            Self::Four => "4",
            Self::Three => "3",
            Self::Two => "2",
        };

        write!(f, "{:2}", value)
    }
}

pub const CARD_VALUES: &[CardValue] = &[
    CardValue::Ace,
    CardValue::King,
    CardValue::Queen,
    CardValue::Jack,
    CardValue::Ten,
    CardValue::Nine,
    CardValue::Eight,
    CardValue::Seven,
    CardValue::Six,
    CardValue::Five,
    CardValue::Four,
    CardValue::Three,
    CardValue::Two,
];

#[derive(Clone, Debug)]
pub struct Card {
    pub suit: CardSuit,
    pub value: CardValue,
}

impl Display for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let contents = format!("{}{}", self.value, self.suit);
        write!(f, "{:^4}", contents)
    }
}

#[derive(Clone, Debug, Default)]
pub struct CardGroup {
    pub cards: Vec<Card>,
}

impl CardGroup {
    pub fn add(&mut self, card: Card) {
        self.cards.push(card);
    }
}

impl<'a> FromIterator<&'a Card> for CardGroup {
    fn from_iter<T: IntoIterator<Item = &'a Card>>(iter: T) -> Self {
        let cards = iter
            .into_iter()
            .map(|card| card.clone())
            .collect();

        Self { cards }
    }
}

impl Display for CardGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let card_width = 3;
        let padding = 2;

        let mut result = String::new();

        let render_border = || {
            let mut border = String::new();

            for _ in 0..self.cards.len() {
                border.push_str(&"-".repeat(card_width));
                border.push_str(&" ".repeat(padding));
            }

            border
        };

        let render_card_names = || {
            let mut card_names = String::new();

            for card in &self.cards {
                let card_name = format!("{}{}", card.value, card.suit);
                card_names.push_str(&format!(
                    "{:width$}",
                    card_name,
                    width = card_width + padding
                ));
            }

            card_names
        };

        result.push_str(&render_border());
        result.push('\n');
        result.push_str(&render_card_names());
        result.push('\n');
        result.push_str(&render_border());

        write!(f, "{}", result)
    }
}
