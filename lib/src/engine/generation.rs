use crate::data::*;

use rand::RngExt;

impl Model {
    pub fn process(&mut self, stream: &TokensStream) -> TokenId {
        self.predict_token(stream).0
    }

    pub fn prediction_weights_map(&self, stream: &TokensStream) -> WeightsMap {
        let unknown_token = self.vocabulary().unknown_token_id();
        let default_map = WeightsMap::default();

        let last = stream.last().unwrap_or(&unknown_token);
        let last_map = self
            .connections()
            .get_weights_from(*last)
            .unwrap_or(&default_map);

        if last_map.is_empty() {
            return default_map;
        }

        let context: &[TokenId] = &stream[stream.len().saturating_sub(4)..];

        let mut context_map = WeightsMap::default();

        for (i, t) in context.iter().rev().enumerate() {
            if let Some(map) = self.connections().get_weights_from(*t) {
                for (id, weight) in map.iter() {
                    context_map.add_weight(*id, **weight / i.max(1) as f32);
                }
            }
        }
        context_map.retain(|id, _| last_map.contains_id(*id));
        context_map
    }

    pub fn predict_token(&self, stream: &TokensStream) -> (TokenId, Weight) {
        let mut rng = rand::rng();
        let unknown_token = self.vocabulary().unknown_token_id();

        let mut prediction_map = self.prediction_weights_map(stream);

        if prediction_map.is_empty() {
            return (unknown_token, Weight::from(0.0));
        }

        prediction_map.normalize_weights();

        let mut target = rng.random_range(0.0..prediction_map.weights_sum());
        for (id, weight) in prediction_map.iter() {
            target -= **weight;
            if target <= 0.0 {
                return (*id, *weight);
            }
        }
        (unknown_token, Weight::from(0.0))
    }
}
