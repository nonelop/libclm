use super::base::model::{ConnectionsMap, DataError, Model, TokensStream};

use bimap::BiMap;
use ordered_float::OrderedFloat;

impl ConnectionsMap {
    pub fn from_stream(stream: &TokensStream, model: &Model) -> Result<Self, DataError> {
        let mut result = ConnectionsMap::default();

        for tokens in stream.windows(2) {
            let (t1, t2) = (&tokens[0], &tokens[1]);

            if let Some(root) =
                result.get_mut(&model.get_token_id(t1).ok_or(DataError::NoSuchToken)?)
            {
                if let Some((token, mut weight)) =
                    root.remove_by_left(&model.get_token_id(t2).ok_or(DataError::NoSuchConnection)?)
                {
                    weight += 1.0;
                    root.insert(token, weight);
                } else {
                    root.insert(
                        model.get_token_id(t2).ok_or(DataError::NoSuchToken)?,
                        OrderedFloat(1.0),
                    );
                }
            } else {
                let mut connetion: BiMap<u64, OrderedFloat<f32>> = BiMap::new();
                connetion.insert(
                    model.get_token_id(t2).ok_or(DataError::NoSuchToken)?,
                    OrderedFloat(1.0),
                );

                result.insert(
                    model.get_token_id(t1).ok_or(DataError::NoSuchToken)?,
                    connetion,
                );
            }
        }
        Ok(result)
    }
}
