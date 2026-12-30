use std::collections::HashSet;

use crate::data::*;

use rand::RngExt;

impl Model {
    pub fn process(&mut self, stream: &TokensStream) -> TokenId {
        let predict = self.predict_token(stream, Some(PredictPosition(1)));
        self.push_predict(predict);

        if let Some(tok) = self.take_current_prediction() {
            return tok;
        } else {
            self.predict_token(stream, Some(PredictPosition(1))).0
        }
    }

    pub fn prediction_weights_map(
        &self,
        stream: &TokensStream,
        pos: Option<PredictPosition>,
    ) -> WeightsMap {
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

        let mut allowed: HashSet<(TokenId, PredictPosition)> =
            HashSet::with_capacity(last_map.len());
        for (id, position) in last_map.keys() {
            if pos.is_none() || pos == Some(*position) {
                allowed.insert((*id, *position));
            }
        }

        if allowed.is_empty() {
            return default_map;
        }

        let context: &[TokenId] = &stream[stream.len().saturating_sub(4)..];

        let mut context_map = WeightsMap::default();

        for (i, t) in context.iter().enumerate() {
            if let Some(map) = self.connections().get_weights_from(*t) {
                let offset = context.len() - i;

                for ((id, pos), weight) in map.iter() {
                    if **pos as usize <= offset {
                        continue;
                    }

                    let shifted = PredictPosition((**pos as usize - offset) as u32);
                    if allowed.contains(&(*id, shifted)) {
                        context_map.add_weight(*id, shifted, **weight);
                    }
                }
            }
        }
        context_map
    }

    pub fn predict_token(
        &self,
        stream: &TokensStream,
        pos: Option<PredictPosition>,
    ) -> (TokenId, Weight, PredictPosition) {
        let mut rng = rand::rng();
        let unknown_token = self.vocabulary().unknown_token_id();

        let mut prediction_map = self.prediction_weights_map(stream, pos);

        if prediction_map.is_empty() {
            return (unknown_token, Weight::from(0.0), PredictPosition(1));
        }

        prediction_map.normalize_weights();

        let mut target = rng.random_range(0.0..prediction_map.weights_sum());
        for ((id, predict_pos), weight) in prediction_map.iter() {
            target -= **weight;
            if target <= 0.0 {
                return (*id, *weight, *predict_pos);
            }
        }
        (unknown_token, Weight::from(0.0), PredictPosition(1))
    }
}
