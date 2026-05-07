use crate::{card::CardGroup, table::{Player, Table}};

pub struct Stats<'t> {
    table: &'t Table,
}

impl<'t> From<&'t Table> for Stats<'t> {
    fn from(value: &'t Table) -> Self {
        Stats { table: value }
    }
}
    
impl<'t> Stats<'t> {
    pub fn high_card(&self, player: &str) {
        let mut hand = self.player_hand(player);

        hand.cards.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap());

        let higher = hand.cards.get(0).expect("get highest card");
        let lower = hand.cards.get(1).expect("get next highest card");

        println!("\n{player}, your higest card is the {}", higher);
    }
}

impl<'t> Stats<'t> {
    /// Returns a `CardGroup` created from the named player's hand
    fn player_hand(&self, name: &str) -> CardGroup {
        let player = self.table.player(name);

        CardGroup::from(&player.hand)
    }
}
