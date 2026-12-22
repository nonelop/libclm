use super::ConnectionsMap;
use super::Vocabulary;

use serde::{Deserialize, Serialize};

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

impl Model {
    pub fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    pub fn vocabulary(&self) -> &Vocabulary {
        &self.vocabulary
    }

    pub fn set_vocabulary(&mut self, voc: Vocabulary) {
        self.vocabulary = voc;
    }

    pub fn connections(&self) -> &ConnectionsMap {
        &self.connections
    }

    pub fn mut_connections(&mut self) -> &mut ConnectionsMap {
        &mut self.connections
    }

    pub fn set_connections(&mut self, connections: ConnectionsMap) {
        self.connections = connections
    }
}

impl Metadata {
    pub fn tokens_count(&self) -> u32 {
        self.tokens_count
    }

    pub fn mut_tokens_count(&mut self) -> &mut u32 {
        &mut self.tokens_count
    }
}
