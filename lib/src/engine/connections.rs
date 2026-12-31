use std::collections::HashMap;

use crate::data::*;

impl ConnectionsMap {
    pub fn from_text(text: &str, vocabulary: &Vocabulary) -> Self {
        let mut result = ConnectionsMap::default();

        let max_size = vocabulary.cached_max_token_size();

        if max_size == 0 {
            return result;
        }

        if text.chars().count() < 2 {
            return result;
        }

        let stream = TokensStream::from_text(text, vocabulary);

        for pair in stream.windows(2) {
            result.connect_pair((pair[0], pair[1]), vocabulary);
        }
        result
    }

    pub(crate) fn connect_pair(&mut self, pair: (TokenId, TokenId), vocabulary: &Vocabulary) {
        if let (Token::Unit(left), Token::Unit(right)) =
            (vocabulary.get_token(pair.0), vocabulary.get_token(pair.1))
        {
            self.cross_connect(left, right, vocabulary);
        }
    }

    // cross-connects bytes.
    // e.g. A = "Cat", B = "Dog". Returned conns is Cat -> Dog, at->Dog, at->Do and etc
    pub(crate) fn cross_connect(
        &mut self,
        left: &TokenBytes,
        right: &TokenBytes,
        vocabulary: &Vocabulary,
    ) {
        let left_idcs: Vec<usize> = str::from_utf8(left)
            .expect("UTF-8 Parsing error in left token bytes")
            .char_indices()
            .map(|(i, _)| i)
            .collect();

        let right_idcs: Vec<usize> = str::from_utf8(right)
            .expect("UTF-8 Parsing error in right token bytes")
            .char_indices()
            .map(|(i, c)| i + c.len_utf8())
            .collect();

        for l in &left_idcs {
            let l_id = vocabulary.get_id_by_bytes(TokenBytes::from(Vec::from(&left[*l..])));

            if l_id == vocabulary.unknown_token_id() {
                continue;
            }

            for r in &right_idcs {
                let r_id = vocabulary.get_id_by_bytes(TokenBytes::from(Vec::from(&right[..*r])));

                if r_id == vocabulary.unknown_token_id() {
                    continue;
                }

                self.add_weight(l_id, r_id, *r as f32 / right.len() as f32);
            }
        }
    }

    pub fn add_weight(&mut self, from: TokenId, to: TokenId, value: f32) {
        if let Some(map) = self.get_mut(&from) {
            map.add_weight(to, value);
        } else {
            let map: HashMap<TokenId, Weight> = HashMap::from_iter([(to, Weight::from(value))]);

            self.insert(from, WeightsMap::from(map));
        }
    }

    /// Turn all weights to sum of 1. e.g. {12: 1.0, 53: 7.0, 23: 0.2} -> {12: 0.1, 53: 0.7, 23: 0.2}
    pub fn normalize_weights(&mut self) {
        for (_, map) in self.iter_mut() {
            map.normalize_weights();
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
        self.get(&from)
    }

    pub fn get_weight(&self, from: TokenId, to: TokenId) -> Option<&Weight> {
        let map = self.get_weights_from(from)?;
        map.get_by_id(to)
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
            self.insert(to, Weight::from(value));
        }
    }

    pub fn apply_weights(&mut self, weights: &WeightsMap) {
        for (to, weight) in weights.iter() {
            self.add_weight(*to, **weight);
        }
    }

    pub fn normalize_weights(&mut self) {
        let sum = self.weights_sum();

        if sum != 0.0 {
            for weight in self.values_mut() {
                **weight = **weight / sum;
            }
        }
    }

    pub fn contains_id(&self, id: TokenId) -> bool {
        self.contains_key(&id)
    }

    /// Sort weights from more to less
    pub fn sorted_to_less(&mut self) -> Vec<(&TokenId, &Weight)> {
        let mut vec = Vec::from_iter(self.iter());

        vec.sort_by(|(_, l_weight), (_, r_weight)| r_weight.cmp(l_weight));

        vec
    }

    pub fn weights_sum(&self) -> f32 {
        self.values().map(|w| **w).sum()
    }
}
