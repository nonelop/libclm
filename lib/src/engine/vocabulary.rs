use std::collections::HashMap;

use crate::data::*;

impl Vocabulary {
    pub fn from_text(text: &str, required_number: usize) -> Self {
        let mut result = Self::default();

        for c in text.chars() {
            eprintln!("{:?}", result.append(Token::Unit(c.to_string())));
            eprintln!("{c}")
        }

        let mut stream = TokensStream::from_text(text, &result);

        let mut total = 0;

        let mut frequency: HashMap<(TokenId, TokenId), usize> = HashMap::new();

        while total < required_number {
            let mut most_frequent: ((TokenId, TokenId), usize) =
                ((result.unknown_token_id(), result.unknown_token_id()), 0);

            for pair in stream.windows(2) {
                if total >= required_number {
                    return result;
                }
                
                eprintln!("{:?} -- {:?}", pair[0], pair[1]);

                if let Some(value) = frequency.get_mut(&(pair[0], pair[1])) {
                    *value += 1;

                    if *value > most_frequent.1 {
                        most_frequent = ((pair[0], pair[1]), *value)
                    }
                } else {
                    frequency.insert((pair[0], pair[1]), 1);

                    if most_frequent.1 < 1 {
                        most_frequent = ((pair[0], pair[1]), 1);
                    }
                }
            }
            
            eprintln!("{:?}", most_frequent);
            eprintln!("{:?}", frequency);
            
            if most_frequent.0.0 == result.unknown_token_id() {
                break;
            }

            if let None = result.append(Token::Unit(format!(
                "{}{}",
                result.get_token(most_frequent.0.0),
                result.get_token(most_frequent.0.1),
            ))) {
                total += 1;
            }

            frequency.clear();
            
            stream = TokensStream::from_text(text, &result);
        }

        result
    }

    pub fn tokens_count(&self) -> usize {
        self.len()
    }

    pub fn get_token(&self, id: TokenId) -> &Token {
        if id == self.eof_token_id() {
            return &Token::EOF;
        } else if id == self.unknown_token_id() {
            return &Token::Unk;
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
        TokenId(1)
    }

    pub const fn unknown_token_id(&self) -> TokenId {
        TokenId(0)
    }
}

fn clear_from_eofs(text: &str, eof: &str) -> String {
    if eof.is_empty() {
        return text.to_string();
    }
    text.replace(eof, " ")
}

#[test]
fn test() {
    let vocab = Vocabulary::from_text("HHello, world world world salad salary", 12);
    let stream = TokensStream::from_text("worlds", &vocab);
    
    eprintln!("{:?}", vocab);
    eprintln!("{:?}", stream);
}