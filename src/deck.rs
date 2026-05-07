use crate::{
    card::{CARD_SUITS, CARD_VALUES, Card, CardSuit, CardValue},
    naive_random::naive_random,
};

#[derive(Debug)]
pub struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    pub fn new() -> Deck {
        let mut cards: Vec<Card> = vec![];

        for suit in CARD_SUITS {
            for value in CARD_VALUES {
                cards.push(Card {
                    suit: CardSuit::from(suit),
                    value: CardValue::from(value),
                });
            }
        }

        let sort_threshold = 0.49;

        let compute_weighted_cards = |cards: &Vec<Card>| -> Vec<(std::cmp::Ordering, Card)> {
            cards
                .iter()
                .map(|card| {
                    let random = naive_random();

                    (random.total_cmp(&sort_threshold), Card::from(card))
                })
                .collect()
        };

        let mut weighted_cards: Vec<(std::cmp::Ordering, Card)> = compute_weighted_cards(&cards);

        for _ in 0..100 {
            weighted_cards = weighted_cards
                .iter()
                .map(|(_, card)| {
                    let random = naive_random();

                    (random.total_cmp(&sort_threshold), Card::from(card))
                })
                .collect();

            weighted_cards.sort_by(|(a, _), (_, _)| *a);
        }

        Deck {
            cards: weighted_cards
                .iter()
                .map(|(_, card)| Card::from(card))
                .collect(),
        }
    }

    pub fn take_top_card(&mut self) -> Option<Card> {
        self.cards.pop()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    #[test]
    fn the_top_5_cards_in_the_deck_are_random() {
        let mut counts: HashMap<String, usize> = HashMap::new();

        let n_shuffles = 500;

        for _ in 0..n_shuffles {
            let deck = Deck::new();

            let first_five = deck.cards.iter().skip(0).take(5);
            for card in first_five {
                let card = format!("{}", card);

                counts
                    .entry(card)
                    .and_modify(|count| *count += 1)
                    .or_insert(1);
            }
        }

        assert!(
            counts.len() == 52,
            "accross {n_shuffles} shuffles, each card appeared in the first 5 drawn from the deck"
        );

        let count_values: Vec<f64> = counts.values().map(|&x| x as f64).collect();
        let standard_dev = calculate_std_dev(&count_values);

        assert!(standard_dev.is_some(), "Standard Deviation was calculated");
        assert!(standard_dev.unwrap() < 10.0);
    }

    fn calculate_std_dev(data: &[f64]) -> Option<f64> {
        let count = data.len();
        if count < 2 {
            return None;
        } // Need at least 2 points for sample SD

        // 2. Calculate the Mean
        let mean = data.iter().sum::<f64>() / count as f64;

        // 3. Sum of Squared Differences
        let variance = data
            .iter()
            .map(|&value| {
                let diff = mean - value;
                diff * diff
            })
            .sum::<f64>()
            / (count - 1) as f64; // Use (count) for Population SD

        // 4. Square root of variance
        Some(variance.sqrt())
    }
}
