use std::collections::HashMap;
use std::ops::Deref;

use super::{Token, TokenId};

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub struct Vocabulary(HashMap<Token, TokenId>);

impl Vocabulary {
    pub(crate) fn append(&mut self, token: Token, id: TokenId) -> Option<TokenId> {
        self.0.insert(token, id)
    }
}

impl Deref for Vocabulary {
    type Target = HashMap<Token, TokenId>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
