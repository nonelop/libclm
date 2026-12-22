use crate::data::*;

#[test]
fn voc_add_token() {
    let mut voc = Vocabulary::default();

    voc.add_token(Token::Unit("bun".to_string()));
    voc.add_token(Token::Unit("cat".to_string()));
    voc.add_token(Token::Unit("bun".to_string()));

    assert_eq!(voc.get(&Token::Unit("bun".to_string())), Some(&TokenId(1)));
    assert_eq!(voc.get(&Token::Unit("cat".to_string())), Some(&TokenId(2)));
}

#[test]
fn voc_max_token_size() {
    let mut voc = Vocabulary::default();

    voc.add_token(Token::Unit("A".to_string()));
    voc.add_token(Token::Unit("Poop".to_string()));

    assert_eq!(voc.max_token_size(), 4);
}

#[test]
fn voc_from_text() {
    let voc = Vocabulary::from_text("Hello, World!", 10);

    assert_eq!(voc.get(&Token::Unit("H".to_string())), Some(&TokenId(1)));
    assert_eq!(voc.get(&Token::Unit("!".to_string())), Some(&TokenId(10)));
    assert_eq!(voc.get(&Token::Unit("o".to_string())), Some(&TokenId(4)))
}

#[test]
fn stream_from_text() {
    let voc = Vocabulary::from_text("Hello, World!", 10);

    let stream = TokensStream::from_text("World Hello", &voc);

    assert_eq!(stream[6], TokenId(1));
    assert_eq!(stream[7], TokenId(2));
    assert_eq!(stream[1], TokenId(4));
}

#[test]
fn conns_from_stream() {
    let voc = Vocabulary::from_text(
        "the man and the woman went to the store in the city to get some fresh bread for their children",
        128,
    );

    let stream = TokensStream::from_text("frogs are cool", &voc);

    let conns = ConnectionsMap::from_stream(&stream);

    assert_eq!(
        conns.get_weight(
            *voc.get(&Token::Unit("fr".to_string())).unwrap(),
            *voc.get(&Token::Unit("o".to_string())).unwrap()
        ),
        Some(&Weight::from(1.0)),
    )
}
