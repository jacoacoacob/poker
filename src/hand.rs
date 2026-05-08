use std::collections::HashMap;

use crate::{card::{Card, CardGroup}, player::{self, Player}, table::{self, Table}};

#[derive(Clone)]
pub enum PokerHand {
  RoyalFlush = 10,
  StraightFlush = 9,
  FourOfAKind = 8,
  FullHouse = 7,
  Flush = 6,
  Straight = 5,
  ThreeOfAKind = 4,
  TwoPair = 3,
  Pair = 2,
  HighCard = 1,
}

#[derive(Clone)]
pub enum Hand {
    Made(PokerHand),
    Draw(PokerHand),
}

pub struct PlayerHands {
    map: HashMap<String, Vec<Hand>>,
}

impl PlayerHands {
    fn test_royal_flush(&self, table: &Table, player: &Player) -> Option<Hand> {
        let card_1 = player.cards.cards.get(0).unwrap();
        let card_2 = player.cards.cards.get(2).unwrap();

        if card_1.suit == card_2.suit {
            let suit_matches_count = table.community_cards.cards
                .iter()
                .filter(|card| card.suit == card_1.suit)
                .count();
            
        }

        None
    }
}

impl From<&Table> for PlayerHands {
    fn from(table: &Table) -> Self {
        let CardGroup { mut cards } = table.community_cards.clone();
        
        for player in &table.players {
            cards.extend(player.cards.cards.clone());
        }

        let mut hands = PlayerHands { map: HashMap::new() };

        for player in &table.players {

            let mut player_hands = vec![];

            if let Some(hand) = hands.test_royal_flush(table, player) {
                player_hands.push(hand);
            }

            let player_name = player.name.to_string();
            
            hands.map.entry(player_name).insert_entry(player_hands);
        }

        hands
    }
}
