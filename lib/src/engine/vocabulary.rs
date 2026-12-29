use crate::data::{Token, TokenId, Vocabulary};

impl Vocabulary {
    pub fn from_text(text: &str, required_number: u32) -> Self {
        let mut result = Self::default();
        let chars: Vec<char> = text.chars().collect();
        let mut total_n: u32 = 0;

        for len in 1..=2048 {
            if len > chars.len() {
                break;
            }

            for token in chars.windows(len) {
                if total_n >= required_number {
                    return result;
                }

                if let None = result.add_token(Token::Unit(token.iter().collect())) {
                    total_n += 1;
                }
            }
        }

        result
    }

    pub fn add_token(&mut self, token: Token) -> Option<TokenId> {
        if let Some(id) = self.get(&token) {
            return Some(*id);
        }
        self.append(token, TokenId(self.tokens_count() + 1));
        None
    }

    pub fn tokens_count(&self) -> u32 {
        self.len() as u32
    }

    pub fn get_token(&self, id: TokenId) -> &Token {
        if id == self.eof_token_id() {
            return &Token::EOF;
        }
        
        (*id as usize)
            .checked_sub(1)
            .and_then(|i| self.id_to_token().get(i))
            .unwrap_or(&Token::Unk)
    }

    pub fn get_id(&self, token: &Token) -> TokenId {
        *self.get(token).unwrap_or(&self.unknown_token_id())
    }

    pub const fn eof_token_id(&self) -> TokenId {
        TokenId(u32::MAX - 1)
    }

    pub const fn unknown_token_id(&self) -> TokenId {
        TokenId(u32::MAX - 2)
    }
}
