use super::model::{ConnectionsMap, DataError, Model, ModelMetadata, Token, TokenId};
use crate::tokens::{TokensStream, TokensVocabulary};

use bimap::BiMap;
use ordered_float::OrderedFloat;

impl Model {
    pub fn get_metadata(&self) -> &ModelMetadata {
        &self.metadata
    }

    pub fn get_mut_metadata(&mut self) -> &mut ModelMetadata {
        &mut self.metadata
    }

    pub fn get_token_id(&self, token: &Token) -> Option<TokenId> {
        self.tokens.get(token).copied()
    }

    pub fn get_token_by_id(&self, id: TokenId) -> Option<&Token> {
        self.tokens.get_token_by_id(id)
    }
    
    pub fn set_vocabulary(&mut self, voc: TokensVocabulary) {
        let mut max_size = 0;
        for (token, _) in voc.iter() {
            if let Token::Unit(unit) = token {
                max_size = unit.chars().count();
            }
        }
        
        self.tokens = voc;
        println!("{:?}", self.tokens);
        self.metadata.max_token_size = max_size as u32
    }

    /// Add new token to vocabluary, without syncing
    pub fn add_token(&mut self, token: Token) {
        let tokens_count = self.get_metadata().tokens_count;
        
        let try_insert = self
            .tokens
            .insert(token, tokens_count);

        if let None = try_insert {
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

        let mut connection: BiMap<TokenId, OrderedFloat<f32>> = BiMap::new();
        connection.insert(to_id, weight);

        self.connections.insert(from_id, connection);

        Ok(())
    }

    pub fn set_connections_map_from_stream(
        &mut self,
        stream: &TokensStream,
    ) -> Result<(), DataError> {
        self.connections = ConnectionsMap::from_stream(stream)?;
        Ok(())
    }
}
