use super::model::{ConnectionsMap, DataError, Model, ModelMetadata, Token, TokensStream};

use bimap::BiMap;
use ordered_float::OrderedFloat;

impl Model {
    pub fn get_metadata(&self) -> &ModelMetadata {
        &self.metadata
    }

    pub fn get_mut_metadata(&mut self) -> &mut ModelMetadata {
        &mut self.metadata
    }

    pub fn get_token_id(&self, token: &Token) -> Option<u64> {
        self.tokens.get_by_left(token).copied()
    }

    /// Add new token to vocabluary, without syncing
    pub fn add_token(&mut self, token: Token) {
        let try_insert = self
            .tokens
            .insert_no_overwrite(token, self.get_metadata().tokens_count);

        if let Ok(()) = try_insert {
            self.get_mut_metadata().tokens_count += 1;
        }
    }

    pub fn add_connection(
        &mut self,
        from: Token,
        to: Token,
        weight: OrderedFloat<f32>,
    ) -> Result<(), DataError> {
        let (from_id, to_id) = (
            self.get_token_id(&from).ok_or(DataError::NoSuchToken)?,
            self.get_token_id(&to).ok_or(DataError::NoSuchToken)?,
        );

        let mut connection: BiMap<u64, OrderedFloat<f32>> = BiMap::new();
        connection.insert(to_id, weight);

        self.connections.insert(from_id, connection);

        Ok(())
    }

    pub fn set_connections_map_from_stream(
        &mut self,
        stream: &TokensStream,
    ) -> Result<(), DataError> {
        self.connections = ConnectionsMap::from_stream(stream, self)?;
        Ok(())
    }
}
