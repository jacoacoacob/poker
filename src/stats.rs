use crate::{card::CardGroup, hand::Hand, table::Table};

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
        let CardGroup { mut cards } = self.player_cards(player).clone();

        cards.sort_by(|a, b| b.value.partial_cmp(&a.value).unwrap());

        let higher = cards.get(0).expect("get highest card");
        let lower = cards.get(1).expect("get next highest card");

        println!("\n{player}, your higest card is the {}", higher);
    }
}

impl<'t> Stats<'t> {
    /// Returns a `CardGroup` created from the named player's hand
    fn player_cards(&self, player: &str) -> &CardGroup {
        &self.table.player(player).cards
    }

    fn community_cards(&self) -> &CardGroup {
        &self.table.community_cards
    }
}
