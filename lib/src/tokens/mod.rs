//! Working with text, tokens stream, text parsing

use super::base::model::{Token, TokensStream};

use std::fmt::Display;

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
                        stream.0.push(Token::Word(std::mem::take(&mut buffer)));
                    }
                    stream.0.push(Token::from_char(c));
                }
            }
        }
        stream.0.push(Token::Word(buffer));
        stream
    }

    pub fn add_eof(&mut self) {
        self.push(Token::EOF);
    }

    pub fn with_eof(mut self) -> Self {
        self.push(Token::EOF);
        self
    }
}

impl From<String> for Token {
    fn from(value: String) -> Self {
        if value == " " {
            Self::Space
        } else if value == "," {
            Self::Comma
        } else if value == "." {
            Self::Dot
        } else {
            Self::Word(value)
        }
    }
}

impl From<Token> for String {
    fn from(value: Token) -> Self {
        match value {
            Token::Word(word) => word,
            Token::Space => String::from(" "),
            Token::Comma => String::from(","),
            Token::Dot => String::from("."),
            Token::EOF => String::from(""),
        }
    }
}

impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Word(word) => write!(f, "{word}"),
            Token::Space => write!(f, " "),
            Token::Comma => write!(f, ","),
            Token::Dot => write!(f, "."),
            Token::EOF => write!(f, "\n"),
        }
    }
}
