use crate::data::*;

use super::ConnectionsMap;
use super::Vocabulary;

use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default, Eq, PartialEq, Clone)]
pub struct Metadata {
    tokens_count: u32,
    max_token_size: u32,

    model_name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Default, Eq, PartialEq, Clone)]
pub struct Model {
    metadata: Metadata,
    vocabulary: Vocabulary,
    connections: ConnectionsMap,

    prediction_stream: Vec<Option<(TokenId, Weight)>>,
}

pub struct TrainConfig {
    pub tokens_count: u32,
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

    pub fn push_predict(&mut self, predict: (TokenId, Weight, PredictPosition)) {
        let (id, weight, pos) = predict;

        if id != self.vocabulary().unknown_token_id() {
            let predict_window = 10; // Prediction stream len is not bigger than it.

            if *pos > self.prediction_stream.len() as u32 {
                self.prediction_stream.resize((*pos as usize).max(1), None);
            }

            let idx = (*pos as usize).saturating_sub(1);

            if let Some(None) = self.prediction_stream.get(idx) {
                self.prediction_stream[(*pos as usize).saturating_sub(1)] = Some((id, weight));
            } else if let Some(Some((_, tok_w))) = self.prediction_stream.get(idx) {
                if weight > *tok_w {
                    self.prediction_stream[(*pos as usize).saturating_sub(1)] = Some((id, weight));
                }
            }

            if self.prediction_stream.len() > predict_window {
                self.prediction_stream
                    .drain(..self.prediction_stream.len() - predict_window);
            }
        }
    }

    pub fn predictions_len(&self) -> usize {
        self.prediction_stream.len()
    }

    /// Return first element of prediction stream
    pub fn take_current_prediction(&mut self) -> Option<TokenId> {
        if !self.prediction_stream.is_empty() {
            if let Some((id, _)) = self.prediction_stream.remove(0) {
                Some(id)
            } else {
                None
            }
        } else {
            None
        }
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
