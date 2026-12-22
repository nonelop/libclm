use std::collections::HashMap;

use crate::data::{ConnectionsMap, Weight};
use crate::data::{TokenId, TokensStream};

impl ConnectionsMap {
    pub fn from_stream(stream: &TokensStream) -> Self {
        let mut result = ConnectionsMap::default();

        for tokens in stream.windows(2) {
            result.add_weight(tokens[0], tokens[1]);
        }

        result
    }

    pub fn add_weight(&mut self, from: TokenId, to: TokenId) {
        if let Some(map) = self.get_mut(&from) {
            if let Some(weight) = map.get_mut(&to) {
                **weight += 1.0;
            } else {
                map.insert(to, Weight::from(1.0));
            }
        } else {
            let map: HashMap<TokenId, Weight> = HashMap::from_iter([(to, Weight::from(1.0))]);

            self.insert(from, map);
        }
    }

    pub fn get_weight(&self, from: TokenId, to: TokenId) -> Option<&Weight> {
        if let Some(map) = self.get(&from) {
            if let Some(weight) = map.get(&to) {
                return Some(weight);
            }
        }
        None
    }
}
