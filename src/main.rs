mod card;
mod deck;
mod hand;
mod naive_random;
mod player;
mod stats;
mod table;
mod user_input;

use crate::{stats::Stats, table::Table, user_input::Prompt};

fn main() {
    let mut table = Table::builder()
        .player("mr. x")
        .player("mr. zed")
        .player("you")
        .deal();

    println!("\nYour Cards\n{}\n", table.player("you").cards);

    Prompt::pause();

    table.flip_the_flop_turn_river();
    
    println!("The Flop\n{}\n", table.community_cards);

    Prompt::pause();

    table.flip_the_flop_turn_river();

    println!("The Turn\n{}\n", table.community_cards);

    Prompt::pause();
    
    table.flip_the_flop_turn_river();
    
    println!("The River\n{}\n", table.community_cards);
    
    Prompt::pause();
    
    println!("And here are the hands");

    for player in &table.players {
        println!("\n{}\n{}", player.name, player.cards);
    }
}
