use std::collections::HashMap;
use std::ops::Deref;

use super::tokens::{Token, TokenId};

use serde::{Serialize, Deserialize};

#[derive(Debug, Default, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub struct Vocabulary(HashMap<Token, TokenId>);

impl Deref for Vocabulary {
    type Target = HashMap<Token, TokenId>;
    
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}