use crate::data::{Token, TokenBytes, TokensStream, Vocabulary};

impl Token {
    pub fn from_str(v: &str, vocabulary: &Vocabulary) -> Self {
        let token = Token::Unit(TokenBytes::from(Vec::from(v.as_bytes())));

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

        let bytes = text.as_bytes();
        let count = text.len();

        let mut index: usize = 0;

        // let eof_token = "<|eos|>".as_bytes();
        // let eof_len = eof_token.len();

        while index < count {
            // if bytes[index..(index + eof_len).min(count)] == *eof_token {
            //     result.push(vocabulary.eof_token_id());
            //     index += eof_len;
            //     continue;
            // }

            let max_offset = (count - index).min(max_token_size as usize);

            // if let Some(pos) = bytes[index..index + max_offset]
            //     .iter()
            //     .position(|&c| c == b'<')
            // {
            //     if pos > 0 {
            //         max_offset = pos;
            //     }
            // }

            let fault_index: usize = text[index..].chars().next().map_or(1, |c| c.len_utf8());

            for offset in (1..=max_offset).rev() {
                let token_end = index + offset;

                if let Some(id) = vocabulary.get(&Token::Unit(TokenBytes::from_bytes(
                    &bytes[index..token_end],
                ))) {
                    result.push(*id);
                    index = token_end;
                    break;
                }

                if offset == 1 {
                    result.push(vocabulary.unknown_token_id());
                    index += fault_index;
                }
            }
        }
        result
    }
}

impl TokenBytes {
    pub fn from_chars(chars: &[char]) -> Self {
        TokenBytes::from(chars.iter().collect::<String>().into_bytes())
    }

    pub fn from_bytes(bytes: &[u8]) -> Self {
        TokenBytes::from(Vec::from(bytes))
    }
}
