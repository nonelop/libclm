//! This module contains enums and structs, representing data and files
//! Their convertations From / Into, Serialization / Deserialization.
//! It was used anywhere in libclm for working with models, files, etc

use std::collections::HashMap;
use std::ops::Deref;

use bimap::BiMap;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
#[serde(into = "String", from = "String")]
pub enum Token {
    Word(String),
    Space,
    Comma,
    Dot,
}

#[derive(Debug)]
pub struct TokensStram(pub Vec<Token>);

#[derive(Serialize, Deserialize)]
pub struct Connection(HashMap<u64, f32>);

#[derive(Serialize, Deserialize)]
pub struct ConnectionsMap(HashMap<u64, Vec<Connection>>);

#[derive(Serialize, Deserialize)]
pub struct ModelMetadata {
    pub tokens_count: u64,
}

#[derive(Serialize, Deserialize)]
pub struct Model {
    pub metadata: ModelMetadata,
    pub tokens: BiMap<Token, u64>,
    pub connections: ConnectionsMap,
}

impl Default for ModelMetadata {
    fn default() -> Self {
        Self { tokens_count: 0 }
    }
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

impl Default for ConnectionsMap {
    fn default() -> Self {
        Self(HashMap::new())
    }
}

impl From<String> for Token {
    fn from(value: String) -> Self {
        if value == " ".to_string() {
            return Self::Space;
        } else if value == ",".to_string() {
            return Self::Comma;
        } else if value == ".".to_string() {
            return Self::Dot;
        } else {
            return Self::Word(value);
        }
    }
}

impl From<Token> for String {
    fn from(value: Token) -> Self {
        match value {
            Token::Word(word) => String::from(word),
            Token::Space => String::from(" "),
            Token::Comma => String::from(","),
            Token::Dot => String::from("."),
        }
    }
}

impl Deref for TokensStram {
    type Target = Vec<Token>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
