use crate::data::{Token, TokensStream, Vocabulary};

impl Token {
    pub fn from_str(v: &str, vocabulary: &Vocabulary) -> Self {
        let token = Token::Unit(v.to_string());

        if vocabulary.get_id(&token) == vocabulary.unknown_token_id() {
            return Token::Unk;
        }
        token
    }
}

impl TokensStream {
    pub fn from_text(text: &str, vocabulary: &Vocabulary) -> TokensStream {
        let mut result = TokensStream::default();
        let max_token_size = vocabulary.cached_max_token_size();

        let chars: Vec<char> = text.chars().collect();
        let count = chars.len();

        let mut offset = 0;

        while offset < count {
            for len in (1..=max_token_size.min(count - offset)).rev() {
                if let Some(id) = vocabulary.get(&Token::Unit(
                    chars[offset..offset + len].iter().collect::<String>(),
                )) {
                    result.push(*id);
                    offset += len;
                    break;
                }

                if len == 1 {
                    result.push(vocabulary.unknown_token_id());
                    offset += 1;
                }
            }
        }
        result
    }
}
