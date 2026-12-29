use std::collections::HashMap;
use std::ops::{Deref, DerefMut};

use super::{Token, TokenId};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub struct Vocabulary {
    map: HashMap<Token, TokenId>,
    id_to_token: Vec<Token>,
    max_token_size: u32,
}

impl Vocabulary {
    pub(crate) fn append(&mut self, token: Token, id: TokenId) -> Option<TokenId> {
        if let Some(id) = self.get(&token) {
            return Some(*id);
        }
        
        if let Token::Unit(unit) = &token {
            let len = unit.chars().count() as u32;
            if len > self.max_token_size {
                self.max_token_size = len;
            }
        }

        if id != self.eof_token_id() && id != self.unknown_token_id() {
            let idx = *id as usize - 1;
            if idx >= self.id_to_token.len() {
                self.id_to_token.resize(idx + 1, Token::Unk);
            }
            self.id_to_token[idx] = token.clone();
        }

        self.map.insert(token, id)
    }

    pub(crate) fn id_to_token(&self) -> &[Token] {
        &self.id_to_token
    }

    pub(crate) fn cached_max_token_size(&self) -> u32 {
        self.max_token_size
    }
}

impl Deref for Vocabulary {
    type Target = HashMap<Token, TokenId>;

    fn deref(&self) -> &Self::Target {
        &self.map
    }
}

impl DerefMut for Vocabulary {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.map
    }
}

impl Default for Vocabulary {
    fn default() -> Self {
        let mut default = Self {
            map: HashMap::new(),
            id_to_token: Vec::new(),
            max_token_size: 0,
        };
        default.append(Token::EOF, default.eof_token_id());
        default.append(Token::Unk, default.unknown_token_id());

        default
    }
}
