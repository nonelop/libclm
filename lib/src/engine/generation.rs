use crate::data::{Model, TokenId, TokensStream, Weight};

use rand::RngExt;

impl Model {
    pub fn predict_token(&self, stream: &TokensStream) -> TokenId {
        let unknown_token = self.vocabulary().unknown_token_id();

        let last = stream.last().unwrap_or(&unknown_token);
        
        let mut rng = rand::rng();

        if let Some(map) = self.connections().get_connections_from(*last) {
            let activation: f32 = rng.random_range(0.0..=1.0);
            
            let mut result = unknown_token;
            let mut total = Weight::from(0.0);

            for (id, weight) in map {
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
