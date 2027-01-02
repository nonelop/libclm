use std::fmt::Display;
use std::ops::{Deref, DerefMut};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Hash, Eq, PartialEq, Serialize, Deserialize)]
pub enum Token {
    Unit(String),
    EOF,
    Unk,
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, Hash, Eq, PartialEq)]
pub struct TokenId(pub usize);

#[derive(Debug, Default, Clone, Eq, PartialEq)]
pub struct TokensStream(Vec<TokenId>);

impl Deref for TokenId {
    type Target = usize;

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

impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Unit(unit) => write!(f, "{unit}"),
            Token::EOF => write!(f, "\n\n"),
            Token::Unk => write!(f, "<unk>"),
        }
    }
}
