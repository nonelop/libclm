use std::collections::HashMap;
use std::ops::Deref;

use super::tokens::TokenId;

use serde::{Serialize, Deserialize};
use ordered_float::OrderedFloat;

#[derive(Debug, Serialize, Deserialize, Default, Eq, PartialEq)]
pub struct ConnectionsMap(HashMap<TokenId, HashMap<TokenId, OrderedFloat<f32>>>);

impl Deref for ConnectionsMap {
    type Target = HashMap<TokenId, HashMap<TokenId, OrderedFloat<f32>>>;
    
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}