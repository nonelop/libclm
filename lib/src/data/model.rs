use super::ConnectionsMap;
use super::Vocabulary;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default, Eq, PartialEq, Clone)]
pub struct Metadata {
    tokens_count: usize,
    max_token_size: usize,

    model_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Default, Eq, PartialEq, Clone)]
pub struct Model {
    metadata: Metadata,
    vocabulary: Vocabulary,
    connections: ConnectionsMap,
}

pub struct TrainConfig {
    pub tokens_count: usize,
    pub name: Option<String>,
}

impl Model {
    pub fn train(text: &str, config: TrainConfig) -> Self {
        let mut model = Self::default();

        let vocabulary = Vocabulary::from_text(text, config.tokens_count);
        model.set_vocabulary(vocabulary);

        let mut connections = ConnectionsMap::from_text(text, model.vocabulary());
        connections.normalize_weights();
        model.set_connections(connections);

        if let Some(name) = config.name {
            model.mut_metadata().set_name(name);
        }

        model
    }

    pub fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    pub fn mut_metadata(&mut self) -> &mut Metadata {
        &mut self.metadata
    }

    pub fn vocabulary(&self) -> &Vocabulary {
        &self.vocabulary
    }

    pub fn mut_vocabulary(&mut self) -> &mut Vocabulary {
        &mut self.vocabulary
    }

    pub fn set_vocabulary(&mut self, vocabulary: Vocabulary) {
        self.vocabulary = vocabulary;
        self.metadata
            .set_tokens_count(self.vocabulary.tokens_count());
        self.metadata
            .set_max_token_size(self.vocabulary.cached_max_token_size());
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
    pub fn tokens_count(&self) -> usize {
        self.tokens_count
    }

    pub fn set_tokens_count(&mut self, new_count: usize) {
        self.tokens_count = new_count;
    }

    pub fn max_token_size(&self) -> usize {
        self.max_token_size
    }

    pub fn set_max_token_size(&mut self, new_size: usize) {
        self.max_token_size = new_size
    }

    pub fn name(&self) -> Option<&String> {
        self.model_name.as_ref()
    }

    pub fn set_name(&mut self, new_name: String) {
        self.model_name = Some(new_name)
    }
}
