use std::collections::HashMap;

use ordered_float::OrderedFloat;

use super::base::model::{DataError, Model, Token, TokenId};
use crate::tokens::TokensStream;

pub trait Generator {
    fn predict_next(&self, context: &TokensStream) -> Result<Token, DataError>;
}

impl Generator for Model {
    fn predict_next(&self, context: &TokensStream) -> Result<Token, DataError> {
        let mut predict_map: HashMap<TokenId, OrderedFloat<f32>> = HashMap::new();

        for tokens in context.windows(2) {
            let (_, t2) = (&tokens[0], &tokens[1]);

            if let Some(weight) =
                predict_map.get_mut(t2)
            {
                *weight += 1.0;
            } else {
                predict_map.insert(
                    *t2,
                    OrderedFloat(1.0),
                );
            }
        }

        // println!("{:?}", predict_map);

        let mut max_weight: OrderedFloat<f32> = OrderedFloat(0.0);
        let mut max_token: Token = Token::EOF;
        for (tok, weight) in predict_map.iter() {
            if *weight >= max_weight {
                max_weight = *weight;
                max_token = self.get_token_by_id(*tok).unwrap().clone();
            }
        }

        Ok(max_token)
    }
}
