use super::base::model::{Model, Token, TokensStream};

pub trait Generator {
    fn predict_next(&self, ctx: &TokensStream) -> Token;
}

impl Generator for Model {
    fn predict_next(&self, ctx: &TokensStream) -> Token {
        Token::Word("I hate you".to_string())
    }
}
