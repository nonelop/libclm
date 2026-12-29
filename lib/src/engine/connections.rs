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

        let context_chunk_size = 10;

        for chunk in stream.chunks(context_chunk_size) {
            for i in 0..chunk.len() {
                for j in i + 1..chunk.len() {
                    result.connect_pair(
                        (chunk[i], chunk[j]),
                        PredictPosition((j - i) as u32),
                        vocabulary,
                    );
                }
            }
        }
        result
    }

    pub fn connect_pair(
        &mut self,
        pair: (TokenId, TokenId),
        pos: PredictPosition,
        vocabulary: &Vocabulary,
    ) {
        if let (Token::Unit(left), Token::Unit(right)) =
            (vocabulary.get_token(pair.0), vocabulary.get_token(pair.1))
        {
            self.cross_connect(left, right, pos, vocabulary);
        }
    }

    /// Return Self with crossed connections of a and b.
    /// e.g. A = "Cat", B = "Dog". Returned conns is Cat -> Dog, at->Dog, t->Dog and etc
    pub fn cross_connect(
        &mut self,
        left: &str,
        right: &str,
        pos: PredictPosition,
        vocabulary: &Vocabulary,
    ) {
        let max_token_size = vocabulary.cached_max_token_size() as usize;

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
                    continue;
                }

                self.add_weight(
                    vocabulary.get_id(&left_token),
                    vocabulary.get_id(&right_token),
                    pos,
                    (j as f32 / 4.0).min(0.65),
                );
            }
        }
    }

    pub fn add_weight(&mut self, from: TokenId, to: TokenId, pos: PredictPosition, value: f32) {
        if let Some(map) = self.get_mut(&from) {
            map.add_weight(to, pos, value);
        } else {
            let map: Vec<(TokenId, Weight, PredictPosition)> =
                Vec::from_iter([(to, Weight::from(value), pos)]);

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
            for (to, weight, pos) in weights.iter() {
                self.add_weight(*from, *to, *pos, **weight);
            }
        }
    }

    pub fn get_weights_from(&self, from: TokenId) -> Option<&WeightsMap> {
        if let Some(map) = self.get(&from) {
            return Some(map);
        }
        None
    }

    pub fn get_weight(&self, from: TokenId, to: TokenId, pos: PredictPosition) -> Option<&Weight> {
        if let Some(map) = self.get_weights_from(from) {
            if let Some(weight) = map.get_by_id(to, pos) {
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

    pub fn max_predict_position(&self) -> u32 {
        let mut max = 0;

        for (_, map) in self.iter() {
            for (_, _, pos) in map.iter() {
                if **pos >= max {
                    max = **pos;
                }
            }
        }
        max
    }
}

impl WeightsMap {
    pub fn add_weight(&mut self, to: TokenId, pos: PredictPosition, value: f32) {
        if let Some(weight) = self.get_mut_by_id(to, pos) {
            **weight += value;
        } else {
            self.push((to, Weight::from(value), pos));
        }
    }

    pub fn apply_weights(&mut self, weights: &WeightsMap) {
        for (to, weight, pos) in weights.iter() {
            self.add_weight(*to, *pos, **weight);
        }
    }

    pub fn normalize_weights(&mut self) {
        let sum: f32 = self.iter().map(|(_, w, _)| **w).sum();

        if sum != 0.0 {
            for (_, weight, _) in self.iter_mut() {
                **weight = **weight / sum;
            }
        }
    }

    pub fn contains_id(&self, id: TokenId, pos: PredictPosition) -> bool {
        for (token_id, _, position) in self.iter() {
            if *token_id == id && *position == pos {
                return true;
            }
        }
        false
    }

    /// Sort weights from more to less
    pub fn sort_to_less(&mut self) {
        self.sort_by(|(_, l_weight, _), (_, r_weight, _)| r_weight.cmp(l_weight));
    }

    pub fn max_predict_position(&self) -> u32 {
        let mut max = 0;

        for (_, _, pos) in self.iter() {
            if **pos >= max {
                max = **pos;
            }
        }
        max
    }

    pub fn weights_sum(&self) -> f32 {
        self.iter().map(|(_, w, _)| **w).sum()
    }
}
