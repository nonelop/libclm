use std::collections::HashMap;
use std::ops::{Deref, DerefMut};

use super::TokenId;

use ordered_float::OrderedFloat;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default, Eq, PartialEq)]
pub struct ConnectionsMap(HashMap<TokenId, WeightsMap>);

#[derive(Debug, Serialize, Deserialize, Default, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct Weight(OrderedFloat<f32>);

#[derive(Debug, Serialize, Deserialize, Default, Eq, PartialEq)]
pub struct WeightsMap(Vec<(TokenId, Weight)>);

impl WeightsMap {
    pub fn get_by_id(&self, id: TokenId) -> Option<&Weight> {
        for (token_id, weight) in self.iter() {
            if *token_id == id {
                return Some(weight);
            }
        }
        None
    }

    pub fn get_mut_by_id(&mut self, id: TokenId) -> Option<&mut Weight> {
        for (token_id, weight) in self.iter_mut() {
            if *token_id == id {
                return Some(weight);
            }
        }
        None
    }
}

impl Deref for ConnectionsMap {
    type Target = HashMap<TokenId, WeightsMap>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for ConnectionsMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Deref for Weight {
    type Target = f32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Weight {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Deref for WeightsMap {
    type Target = Vec<(TokenId, Weight)>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for WeightsMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl From<f32> for Weight {
    fn from(value: f32) -> Self {
        Weight(OrderedFloat(value))
    }
}

impl From<Vec<(TokenId, Weight)>> for WeightsMap {
    fn from(value: Vec<(TokenId, Weight)>) -> Self {
        Self(value)
    }
}
