use std::collections::HashMap;

use bimap::BiMap;
use serde::{Deserialize, Serialize};

#[derive(Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
#[serde(into = "String", from = "String")]
pub enum Token {
    Word(String),
    Space,
}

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
    metadata: ModelMetadata,
    tokens: BiMap<Token, u64>,
    connections: ConnectionsMap,
}

impl Default for ModelMetadata {
    fn default() -> Self {
        Self { tokens_count: 0 }
    }
}

impl From<String> for Token {
    fn from(value: String) -> Self {
        if value == " ".to_string() {
            return Self::Space;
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
        }
    }
}
