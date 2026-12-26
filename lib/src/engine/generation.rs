use crate::data::*;

use rand::RngExt;

impl Model {
    pub fn prediction_weights_map(&self, stream: &TokensStream) -> WeightsMap {
        let unknown_token = self.vocabulary().unknown_token_id();

        let last = stream.last().unwrap_or(&unknown_token);
        let context: Vec<&TokenId> = stream[stream.len().saturating_sub(4)..].iter().collect();

        let mut context_map = WeightsMap::default();

        for t in context.iter() {
            context_map.apply_weights(
                &self
                    .connections()
                    .get_weights_from(**t)
                    .unwrap_or(&WeightsMap::default()),
            );
        }

        context_map.apply_weights(
            &self
                .connections()
                .get_weights_from(*last)
                .unwrap_or(&WeightsMap::default()),
        );
        
        context_map.retain(|(id, _)|{
            self.connections().get_weights_from(*last).unwrap_or(&WeightsMap::default()).contains_id(*id)
        });

        context_map
    }

    pub fn predict_token(&self, stream: &TokensStream) -> TokenId {
        let mut rng = rand::rng();
        let unknown_token = self.vocabulary().unknown_token_id();

        let prediction_map = self.prediction_weights_map(stream);

        let activation: f32 = rng.random_range(0.7..=1.0);

        let mut result = unknown_token;
        let mut total = Weight::from(0.0);

        for (id, weight) in prediction_map.iter() {
            *total += **weight;
            if *total >= activation {
                result = *id;
                break;
            }
        }
        return result;
    }
}
