//! Working with text, tokens stream, text parsing

use super::base::model::{Token, TokenId, Model};

use std::collections::HashMap;
use std::fmt::Display;
use std::ops::{Deref, DerefMut};

use serde::{Serialize, Deserialize};

#[derive(Debug, Default, Clone)]
pub struct TokensStream(pub Vec<TokenId>);

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct TokensVocabulary{
    token_id: HashMap<Token, TokenId>,
    id_token: Vec<Token>,
}

impl TokensVocabulary {
    /// Build a vocabluary from text, which contains required number of tokens.
    pub fn from_text(text: &str, required: u32) -> Self {
        let mut total_n: u32 = 0;
        let mut result: TokensVocabulary = TokensVocabulary::new();

        let chars: Vec<char> = text.chars().collect();
        
        for c in chars {
            if total_n >= required {
                return result;
            }
            
            let try_insert_token = result.token_id.insert(Token::Unit(c.to_string()), total_n);
            
            if let None = try_insert_token {
                result.id_token.insert(total_n as usize, Token::Unit(c.to_string()));
                total_n += 1
            };
        }
        result
    }
    
    pub fn get_token_by_id(&self, id: TokenId) -> Option<&Token> {
        self.id_token.get(id as usize)
    }

    pub fn new() -> Self {
        Self::default()
    }
}

impl TokensStream {
    pub fn from_text(text: &str, model: &Model) -> Self {
        let mut result = TokensStream::new();
        let chars: Vec<char> = text.chars().collect();
        let token_size = model.metadata.max_token_size;
        let mut i = 0;
        
        while i < chars.len() {
            for j in (1..=token_size).rev() {
                let token: String = chars[i..i + j as usize].iter().collect();
                if let Some(id) = model.tokens.get(&Token::Unit(token)) {
                    result.push(*id);
                    i += j as usize;
                    break;
                }
            }
        }
        result
    }
    
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_eof(mut self) -> Self {
        self.push(u32::MAX-1);
        self
    }
}

impl From<String> for Token {
    fn from(value: String) -> Self {
        Self::Unit(value)
    }
}

impl From<Token> for String {
    fn from(value: Token) -> Self {
        match value {
            Token::Unit(unit) => unit,
            _ => "".to_string(),
        }
    }
}

impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Unit(unit) => write!(f, "{unit}"),
            Token::EOF => write!(f, "\n"),
        }
    }
}

impl Deref for TokensVocabulary {
    type Target = HashMap<Token, TokenId>;
    
    fn deref(&self) -> &Self::Target {
        &self.token_id
    }
}

impl DerefMut for TokensVocabulary {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.token_id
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