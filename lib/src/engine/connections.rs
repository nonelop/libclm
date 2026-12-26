use crate::data::{ConnectionsMap, Token, Vocabulary, Weight, WeightsMap};
use crate::data::{TokenId, TokensStream};

impl ConnectionsMap {
    pub fn from_stream(stream: &TokensStream, weight: Option<f32>) -> Self {
        let mut result = ConnectionsMap::default();
        let weight_value = weight.unwrap_or(1.0);

        for tokens in stream.windows(2) {
            result.add_weight(tokens[0], tokens[1], weight_value);
        }

        result
    }

    pub fn from_text(text: &str, vocabulary: &Vocabulary) -> Self {
        let mut result = ConnectionsMap::default();

        let max_size = vocabulary.max_token_size();

        if max_size == 0 {
            return result;
        }

        if text.chars().count() < 2 {
            return result;
        }

        let stream = TokensStream::from_text(text, vocabulary);

        for pair in stream.windows(2) {
            let (left_token, right_token) =
                (vocabulary.get_token(pair[0]), vocabulary.get_token(pair[1]));

            if let Token::Unit(left_unit) = left_token
                && let Token::Unit(right_unit) = right_token
            {
                result.cross_connect(left_unit, right_unit, vocabulary);
            }
        }

        result
    }

    pub fn connect_pair(&mut self, pair: (TokenId, TokenId), vocabulary: &Vocabulary) {
        if let (Token::Unit(left), Token::Unit(right)) =
            (vocabulary.get_token(pair.0), vocabulary.get_token(pair.1))
        {
            self.cross_connect(left, right, vocabulary);
        }
    }

    /// Return Self with crossed connections of a and b.
    /// e.g. A = "Cat", B = "Dog". Returned conns is Cat -> Dog, at->Dog, t->Dog and etc
    pub fn cross_connect(&mut self, left: &str, right: &str, vocabulary: &Vocabulary) {
        let max_token_size = vocabulary.max_token_size() as usize;

        let left_chars: Vec<char> = left.chars().collect();
        let right_chars: Vec<char> = right.chars().collect();

        for i in 1..=max_token_size.min(left_chars.len()) {
            let left_string: String = left_chars[left_chars.len() - i..].iter().collect();
            let left_token = Token::from_str(&left_string, vocabulary);

            for j in 1..=max_token_size.min(right_chars.len()) {
                let right_string: String = right_chars[..j].iter().collect();
                let right_token = Token::from_str(&right_string, vocabulary);

                let left_id = vocabulary.get_id(&left_token);
                let right_id = vocabulary.get_id(&right_token);

                if left_id == vocabulary.unknown_token_id()
                    || right_id == vocabulary.unknown_token_id()
                {
                    println!("Unknown connection");
                    println!("[{left_string}] -> [{right_string}]");
                    continue;
                }

                self.add_weight(
                    vocabulary.get_id(&left_token),
                    vocabulary.get_id(&right_token),
                    (j as f32 / 4.0).min(0.65),
                );
            }
        }
    }

    pub fn add_weight(&mut self, from: TokenId, to: TokenId, value: f32) {
        if let Some(map) = self.get_mut(&from) {
            map.add_weight(to, value);
        } else {
            let map: Vec<(TokenId, Weight)> = Vec::from_iter([(to, Weight::from(value))]);

            self.insert(from, WeightsMap::from(map));
        }
    }

    /// Turn all weights to sum of 1. e.g. {12: 1.0, 53: 7.0, 23: 0.2} -> {12: 0.1, 53: 0.7, 23: 0.2}
    pub fn normalize_weights(&mut self) {
        for (_, map) in self.iter_mut() {
            let sum: f32 = map.iter().map(|(_, w)| **w).sum();

            if sum != 0.0 {
                for (_, weight) in map.iter_mut() {
                    **weight = **weight / sum;
                }
            }
        }
    }

    pub fn apply_connections(&mut self, connections: &ConnectionsMap) {
        for (from, weights) in connections.iter() {
            for (to, weight) in weights.iter() {
                self.add_weight(*from, *to, **weight);
            }
        }
    }

    pub fn get_weights_from(&self, from: TokenId) -> Option<&WeightsMap> {
        if let Some(map) = self.get(&from) {
            return Some(map);
        }
        None
    }

    pub fn get_weight(&self, from: TokenId, to: TokenId) -> Option<&Weight> {
        if let Some(map) = self.get_weights_from(from) {
            if let Some(weight) = map.get_by_id(to) {
                return Some(weight);
            }
        }
        None
    }

    pub fn connections_count(&self) -> u32 {
        let mut count: u32 = 0;

        for (_, map) in self.iter() {
            for _ in map.iter() {
                count += 1;
            }
        }
        count
    }
}

impl WeightsMap {
    pub fn add_weight(&mut self, to: TokenId, value: f32) {
        if let Some(weight) = self.get_mut_by_id(to) {
            **weight += value;
        } else {
            self.push((to, Weight::from(value)));
        }
    }

    pub fn apply_weights(&mut self, weights: &WeightsMap) {
        for (to, weight) in weights.iter() {
            self.add_weight(*to, **weight);
        }
    }
    
    pub fn contains_id(&self, id: TokenId) -> bool {
        for (token_id, _) in self.iter() {
            if *token_id == id {
                return true;
            }
        }
        return false;
    }
}
