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

    pub fn get_connections_from(&self, from: TokenId) -> Option<&HashMap<TokenId, Weight>> {
        if let Some(map) = self.get(&from) {
            return Some(map);
        }
        None
    }

    pub fn get_weight(&self, from: TokenId, to: TokenId) -> Option<&Weight> {
        if let Some(map) = self.get_connections_from(from) {
            if let Some(weight) = map.get(&to) {
                return Some(weight);
            }
        }
        None
    }
}
