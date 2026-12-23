use std::collections::HashMap;
use std::ops::{Deref, DerefMut};

use super::TokenId;

use ordered_float::OrderedFloat;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default, Eq, PartialEq)]
pub struct ConnectionsMap(HashMap<TokenId, HashMap<TokenId, Weight>>);

#[derive(Debug, Serialize, Deserialize, Default, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub struct Weight(OrderedFloat<f32>);

impl Deref for ConnectionsMap {
    type Target = HashMap<TokenId, HashMap<TokenId, Weight>>;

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

impl From<f32> for Weight {
    fn from(value: f32) -> Self {
        Weight(OrderedFloat(value))
    }
}