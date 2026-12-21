//! This module contains enums and structs, representing data and files
//! Their convertations From / Into, Serialization / Deserialization.
//! It was used anywhere in libclm for working with models, files, etc

use std::collections::{HashMap};
use std::ops::{Deref, DerefMut};

use bimap::BiMap;
use ordered_float::OrderedFloat;
use serde::{Deserialize, Serialize};

use crate::tokens::TokensVocabulary;

#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
#[serde(into = "String", from = "String")]
pub enum Token {
    Unit(String),
    EOF,
}

pub type TokenId = u32;

pub const EOF_ID: u32 = u32::MAX - 1;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct ConnectionsMap(HashMap<TokenId, BiMap<TokenId, OrderedFloat<f32>>>);

#[derive(Serialize, Deserialize, Default)]
pub struct ModelMetadata {
    pub tokens_count: u32,
    pub max_token_size: u32,
}

#[derive(Serialize, Deserialize)]
pub struct Model {
    pub metadata: ModelMetadata,
    pub tokens: TokensVocabulary,
    pub connections: ConnectionsMap,
}

#[derive(Debug)]
pub enum DataError {
    NoSuchToken,
    NoSuchConnection,
}

impl Default for Model {
    fn default() -> Self {
        Self {
            metadata: ModelMetadata::default(),
            tokens: TokensVocabulary::default(),
            connections: ConnectionsMap::default(),
        }
    }
}

impl Deref for ConnectionsMap {
    type Target = HashMap<TokenId, BiMap<TokenId, OrderedFloat<f32>>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for ConnectionsMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}