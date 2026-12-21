use super::base::model::{ConnectionsMap, DataError, Model, TokenId};
use crate::tokens::TokensStream;

use bimap::BiMap;
use ordered_float::OrderedFloat;

impl ConnectionsMap {
    pub fn from_stream(stream: &TokensStream) -> Result<Self, DataError> {
        let mut result = ConnectionsMap::default();

        for tokens in stream.windows(2) {
            let (t1, t2) = (&tokens[0], &tokens[1]);
            if let Some(root) =
                result.get_mut(&t1)
            {
                if let Some((token, mut weight)) =
                    root.remove_by_left(&t2)
                {
                    weight += 1.0;
                    root.insert(token, weight);
                } else {
                    root.insert(
                        *t2,
                        OrderedFloat(1.0),
                    );
                }
            } else {
                let mut connetion: BiMap<TokenId, OrderedFloat<f32>> = BiMap::new();
                connetion.insert(
                    *t2,
                    OrderedFloat(1.0),
                );

                result.insert(
                    *t2,
                    connetion,
                );
            }
        }
        Ok(result)
    }
}
