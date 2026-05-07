use crate::{
    card::{Card, CardGroup},
    deck::Deck,
};

#[derive(Debug)]
pub struct Player {
    pub name: String,
    pub hand: CardGroup,
}

#[derive(Debug)]
pub struct Table {
    pub players: Vec<Player>,
    pub deck: Deck,
    pub muck: CardGroup,
    pub community_cards: CardGroup,
}

pub struct TableBuilder {
    player_names: Vec<String>,
}

impl TableBuilder {
    pub fn player(mut self, name: &str) -> Self {
        self.player_names.push(name.to_string());
        self
    }

    /// This TableBuilder's `build` method, but for cards :)
    pub fn deal(self) -> Table {
        let mut table = Table {
            deck: Deck::new(),
            community_cards: CardGroup::default(),
            muck: CardGroup::default(),
            players: self.player_names
                .iter()
                .map(|name| Player {
                    name: name.to_string(),
                    hand: CardGroup::default(),
                })
                .collect(),
        };

        for _ in 0..2 {
            for player in &mut table.players {
                let card = table.deck.take_top_card().expect("take top card");
                player.hand.add(card);
            }
        }

        table
    }
}

impl Table {
    pub fn builder() -> TableBuilder {
        TableBuilder {
            player_names: vec![],
        }
    }

    pub fn player(&self, name: &str) -> &Player {
        self.players
            .iter()
            .find(|player| player.name == name)
            .expect(&format!("find player {}", name))
    }


    /// Deals the flop, the turn, and the river
    /// 
    /// Panics if called more than 3 times
    pub fn flip_the_flop_turn_river(&mut self) {
        match &self.community_cards.cards.len() {
            0 => {
                self.muck.add(self.deck.take_top_card().unwrap());
                for _ in 0..3 {
                    self.community_cards.add(self.deck.take_top_card().unwrap());
                }
            }
            3 => {
                self.muck.add(self.deck.take_top_card().unwrap());
                self.community_cards.add(self.deck.take_top_card().unwrap());
            }
            4 => {
                self.muck.add(self.deck.take_top_card().unwrap());
                self.community_cards.add(self.deck.take_top_card().unwrap());
            }
            _ => {
                panic!("All the cards are already out!");
            }
        }
    }
}
