use crate::data::*;

use rand::RngExt;

impl Model {
    pub fn predict_token(&self, stream: &TokensStream) -> TokenId {
        let mut rng = rand::rng();
        let unknown_token = self.vocabulary().unknown_token_id();

        let last = stream.last().unwrap_or(&unknown_token);
        let context: Vec<&TokenId> = stream[stream.len().saturating_sub(11)..].iter().collect();

        let context_maps: Vec<ConnectionsMap> = context
            .iter()
            .map(|t| {
                self.connections()
                    .get_connections_from(**t)
                    .unwrap_or(ConnectionsMap::default())
            })
            .collect();

        let mut context_map = ConnectionsMap::default();

        for c in context_maps {
            context_map.apply_weights(&c);
        }

        context_map.apply_weights(
            &self
                .connections()
                .get_connections_from(*last)
                .unwrap_or(ConnectionsMap::default()),
        );

        if let Some(map) = context_map.get_weights_from(*last) {
            let activation: f32 = rng.random_range(0.7..=1.0);

            let mut result = unknown_token;
            let mut total = Weight::from(0.0);

            for (id, weight) in map.iter() {
                *total += **weight;
                if *total >= activation {
                    result = *id;
                    break;
                }
            }
            return result;
        } else {
            return unknown_token;
        }
    }
}
