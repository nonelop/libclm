use crate::data::{Token, TokenId, Vocabulary};

impl Vocabulary {
    pub fn from_text(text: &str, required_number: u32) -> Self {
        let mut result = Self::default();
        let chars: Vec<char> = text.chars().collect();
        let mut total_n: u32 = 0;

        for len in 1..=2048 {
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
        let tokens_count = self.values().count();

        if let Some(id) = self.get(&token) {
            return Some(*id);
        } else {
            self.append(token, TokenId(tokens_count as u32 + 1));
            return None;
        }
    }

    pub fn max_token_size(&self) -> u32 {
        let mut result: u32 = 0;

        for (token, _) in self.iter() {
            if let Token::Unit(unit) = token {
                let count = unit.chars().count();

                if count as u32 > result {
                    result = count as u32
                }
            }
        }
        result
    }

    pub fn tokens_count(&self) -> u32 {
        self.values().count() as u32
    }

    pub fn get_token(&self, id: TokenId) -> &Token {
        for (token, token_id) in self.iter() {
            if *token_id == id {
                return token;
            }
        }
        &Token::Unk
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
