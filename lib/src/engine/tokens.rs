use crate::data::{Token, TokensStream, Vocabulary};

impl TokensStream {
    pub fn from_text(text: &str, vocabulary: &Vocabulary) -> TokensStream {
        let mut result = TokensStream::default();
        let max_token_size = vocabulary.max_token_size();
        let chars: Vec<char> = text.chars().collect();
        let count = chars.len();

        let mut index: usize = 0;

        while index < count {
            let max_offset = (count - index).min(max_token_size as usize);
            for offset in (1..=max_offset).rev() {
                let token_index = index + offset;

                let token: String = chars[index..token_index].iter().collect();

                if let Some(id) = vocabulary.get(&Token::Unit(token)) {
                    result.push(*id);
                    index = token_index;
                    break;
                }

                if offset == 1 {
                    result.push(Vocabulary::unknown_token_id());
                    index += 1;
                }
            }
        }
        result
    }
}
