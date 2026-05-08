use crate::card::CardGroup;

#[derive(Debug)]
pub struct Player {
    pub name: String,
    pub cards: CardGroup,
}
