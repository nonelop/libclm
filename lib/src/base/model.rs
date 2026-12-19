//! This module contains enums and structs, representing data and files
//! Their convertations From / Into, Serialization / Deserialization.
//! It was used anywhere in libclm for working with models, files, etc

use std::collections::HashMap;
use std::ops::{Deref, DerefMut};

use bimap::BiMap;
use ordered_float::OrderedFloat;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
#[serde(into = "String", from = "String")]
pub enum Token {
    Word(String),
    EOF,
    Space,
    Comma,
    Dot,
}

#[derive(Debug, Default)]
pub struct TokensStream(pub Vec<Token>);

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct ConnectionsMap(HashMap<u64, BiMap<u64, OrderedFloat<f32>>>);

#[derive(Serialize, Deserialize, Default)]
pub struct ModelMetadata {
    pub tokens_count: u64,
}

#[derive(Serialize, Deserialize)]
pub struct Model {
    pub metadata: ModelMetadata,
    pub tokens: BiMap<Token, u64>,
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
            tokens: BiMap::new(),
            connections: ConnectionsMap::default(),
        }
    }
}

impl From<String> for Token {
    fn from(value: String) -> Self {
        if value == " " {
            Self::Space
        } else if value == "," {
            Self::Comma
        } else if value == "." {
            Self::Dot
        } else {
            Self::Word(value)
        }
    }
}

impl From<Token> for String {
    fn from(value: Token) -> Self {
        match value {
            Token::Word(word) => word,
            Token::Space => String::from(" "),
            Token::Comma => String::from(","),
            Token::Dot => String::from("."),
            Token::EOF => String::from(""),
        }
    }
}

impl Deref for TokensStream {
    type Target = Vec<Token>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Deref for ConnectionsMap {
    type Target = HashMap<u64, BiMap<u64, OrderedFloat<f32>>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for ConnectionsMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}