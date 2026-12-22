use super::vocabulary::Vocabulary;
use super::connections::ConnectionsMap;

use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize, Default, Eq, PartialEq)]
pub struct Metadata {
    tokens_count: u32,
    max_token_size: u32,
    
    model_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Default, Eq, PartialEq)]
pub struct Model {
    metadata: Metadata,
    vocabulary: Vocabulary,
    connections: ConnectionsMap,
}