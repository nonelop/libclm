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

    pub fn mut_metadata(&mut self) -> &mut Metadata {
        &mut self.metadata
    }

    pub fn vocabulary(&self) -> &Vocabulary {
        &self.vocabulary
    }

    pub fn set_vocabulary(&mut self, voc: Vocabulary) {
        self.vocabulary = voc;
        self.metadata
            .set_tokens_count(self.vocabulary.tokens_count());
        self.metadata
            .set_max_token_size(self.vocabulary.max_token_size());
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

    pub fn set_tokens_count(&mut self, new_count: u32) {
        self.tokens_count = new_count;
    }

    pub fn max_token_size(&self) -> u32 {
        self.max_token_size
    }

    pub fn set_max_token_size(&mut self, new_size: u32) {
        self.max_token_size = new_size
    }

    pub fn name(&self) -> Option<&String> {
        self.model_name.as_ref()
    }

    pub fn set_name(&mut self, new_name: String) {
        self.model_name = Some(new_name)
    }
}
