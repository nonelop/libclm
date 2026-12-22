use std::ops::{Deref, DerefMut};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub enum Token {
    Unit(String),
    EOF,
    Unk,
}

#[derive(
    Debug, Default, Clone, Copy, Serialize, Deserialize, Hash, Eq, PartialEq, PartialOrd, Ord,
)]
pub struct TokenId(pub u32);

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

impl DerefMut for TokensStream {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
