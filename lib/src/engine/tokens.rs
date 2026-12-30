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

        let mut index: usize = 0;
        
        let eof_token: Vec<char> = "<|eos|>".chars().collect();
        let eof_len = eof_token.len();

        while index < count {
            if chars[index..(index + eof_len).min(count)] == eof_token {
                result.push(vocabulary.eof_token_id());
                index += eof_len;
                continue;
            }
            
            let mut max_offset = (count - index).min(max_token_size as usize);
            
            if let Some(pos) = chars[index..index + max_offset].iter().position(|&c| c == '<') {
                if pos > 0 {
                    max_offset = pos;
                }
            }
            
            for offset in (1..=max_offset).rev() {
                let token_end = index + offset;

                let token: String = chars[index..token_end].iter().collect();

                if let Some(id) = vocabulary.get(&Token::Unit(token)) {
                    result.push(*id);
                    index = token_end;
                    break;
                }

                if offset == 1 {
                    result.push(vocabulary.unknown_token_id());
                    index += 1;
                }
            }
        }
        result
    }

    /// Return TokensStream where tokens have required len.
    /// If required len > chars count, returned value is equal to TokensStream::from_text(text, vocabulary);
    pub fn from_text_with_len(
        text: &str,
        required_len: u32,
        vocabulary: &Vocabulary,
    ) -> TokensStream {
        let mut result = TokensStream::default();
        let count = text.chars().count();

        if required_len > vocabulary.cached_max_token_size() {
            for _ in 0..count / required_len as usize {
                result.push(vocabulary.unknown_token_id());
            }
            return result;
        }

        if required_len > count as u32 {
            result = TokensStream::from_text(text, vocabulary);
            return result;
        }

        let chars: Vec<char> = text.chars().collect();

        let unknown_token = vocabulary.unknown_token_id();

        let mut i = 0;
        while i < count {
            let offset = (i + required_len as usize).min(count);

            let unit: String = chars[i..offset].iter().collect();

            let token = vocabulary.get(&Token::Unit(unit)).unwrap_or(&unknown_token);

            result.push(*token);
            i += required_len as usize;
        }
        result
    }
}
