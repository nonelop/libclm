//! Working with text, tokens stream, text parsing

use super::base::model::{Model, Token, TokensStream};

impl Token {
    /// Build Token from char. Can be used for tokenize any punctuation mark.
    /// Example:
    /// ```
    ///  # use libclm::base::model::Token;
    /// let token = Token::from_char(',');
    /// assert_eq!(token, Token::Comma)
    /// ```
    pub fn from_char(ch: char) -> Self {
        match ch {
            ' ' => Token::Space,
            ',' => Token::Comma,
            '.' => Token::Dot,
            _ => Token::Word(ch.to_string()),
        }
    }
}

impl TokensStream {
    pub fn from_text(text: &str) -> Self {
        let mut buffer = String::new();
        let mut stream = TokensStream::default();

        for c in text.chars() {
            match Token::from_char(c) {
                Token::Word(next_c) => {
                    buffer.push_str(&next_c);
                }
                _ => {
                    if !buffer.is_empty() {
                        stream
                            .0
                            .push(Token::Word(std::mem::take(&mut buffer)));
                    }
                    stream.0.push(Token::from_char(c));
                }
            }
        }
        stream.0.push(Token::Word(buffer));
        stream
    }
}

impl Model {
    pub fn get_token_id(&self, token: &Token) -> Option<u64> {
        self.tokens.get_by_left(token).copied()
    }
}