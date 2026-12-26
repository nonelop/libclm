use std::collections::HashMap;
use std::ops::{Deref, DerefMut};

use super::{Token, TokenId};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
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

impl DerefMut for Vocabulary {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Default for Vocabulary {
    fn default() -> Self {
        let mut default = Self(HashMap::new());
        default.0.insert(Token::EOF, default.eof_token_id());
        default.0.insert(Token::Unk, default.unknown_token_id());

        default
    }
}
