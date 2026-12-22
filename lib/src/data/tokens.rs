use std::ops::Deref;

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub enum Token {
    Unit(String),
    EOF,
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, Hash, Eq, PartialEq, PartialOrd, Ord)]
pub struct TokenId(u32);

#[derive(Debug, Default, Clone, Eq, PartialEq)]
pub struct TokensStream(Vec<TokenId>);

impl Deref for TokenId {
    type Target = u32;
    
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Deref for TokensStream {
    type Target = Vec<TokenId>;
    
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}