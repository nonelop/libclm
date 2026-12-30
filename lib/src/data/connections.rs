use std::collections::HashMap;
use std::ops::{Deref, DerefMut};

use super::TokenId;

use ordered_float::OrderedFloat;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default, Eq, PartialEq, Clone)]
pub struct ConnectionsMap(HashMap<TokenId, WeightsMap>);

#[derive(Debug, Serialize, Deserialize, Default, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct Weight(OrderedFloat<f32>);

#[derive(
    Debug, Serialize, Deserialize, Default, PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash,
)]
pub struct PredictPosition(pub u32);

#[derive(Debug, Serialize, Deserialize, Default, Eq, PartialEq, Clone)]
pub struct WeightsMap(HashMap<(TokenId, PredictPosition), Weight>);

impl WeightsMap {
    pub fn get_by_id(&self, id: TokenId, pos: PredictPosition) -> Option<&Weight> {
        self.get(&(id, pos))
    }

    pub fn get_mut_by_id(&mut self, id: TokenId, pos: PredictPosition) -> Option<&mut Weight> {
        self.get_mut(&(id, pos))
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

impl Deref for PredictPosition {
    type Target = u32;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for PredictPosition {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Deref for WeightsMap {
    type Target = HashMap<(TokenId, PredictPosition), Weight>;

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

impl From<HashMap<(TokenId, PredictPosition), Weight>> for WeightsMap {
    fn from(value: HashMap<(TokenId, PredictPosition), Weight>) -> Self {
        Self(value)
    }
}
