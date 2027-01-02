use std::collections::HashMap;
use std::ops::{Deref, DerefMut};

use super::{Token, TokenId};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Eq, PartialEq)]
pub struct Vocabulary {
    map: HashMap<Token, TokenId>,
    id_to_token: Vec<Token>,
    max_token_size: usize,
}

impl Vocabulary {
    pub(crate) fn append(&mut self, token: Token) -> Option<TokenId> {
        if token == Token::Unk {
            return Some(self.unknown_token_id());
        } else if token == Token::EOF {
            return Some(self.eof_token_id());
        }
        
        if let Some(id) = self.get(&token) {
            return Some(*id);
        }
        
        if let Token::Unit(str) = &token {
            let size = str.chars().count();
            if size > self.cached_max_token_size() {
                self.set_max_token_size(size);
            }
        }
        
        let id = TokenId(self.tokens_count() + 1);
        
        if id != self.eof_token_id() && id != self.unknown_token_id() {
            let idx = *id as usize - 1;
            if idx >= self.id_to_token.len() {
                self.id_to_token.resize(idx + 1, Token::Unk);
            }
            self.id_to_token[idx] = token.clone();
            
            return self.insert(token, id);
        }
        
        None
    }

    pub(crate) fn id_to_token(&self) -> &[Token] {
        &self.id_to_token
    }

    pub fn cached_max_token_size(&self) -> usize {
        self.max_token_size
    }
    
    pub(crate) fn set_max_token_size(&mut self, value: usize) {
        self.max_token_size = value;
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
        
        let (unk, eof) = (default.unknown_token_id(), default.eof_token_id());
        
        default.insert(Token::EOF, eof);
        
        if default.id_to_token.len() <= *eof {
            default.id_to_token.resize(*eof + 1, Token::Unk);
        }
        default.id_to_token[eof.saturating_sub(1)] = Token::EOF;
        
        default.insert(Token::Unk, unk);
        
        if default.id_to_token.len() <= *unk {
            default.id_to_token.resize(*unk + 1, Token::Unk);
        }
        default.id_to_token[unk.saturating_sub(1)] = Token::Unk;

        default
    }
}
