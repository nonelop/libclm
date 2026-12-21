use super::model::*;

#[test]
fn state_token_id() {
    let mut model = Model::default();

    model.add_token(Token::Unit("Ant".to_string()));

    assert_eq!(
        model.get_token_id(&Token::Unit("Ant".to_string())).unwrap(),
        *model
            .tokens
            .get(&Token::Unit("Ant".to_string()))
            .unwrap()
    )
}

#[test]
fn state_add_token() {
    let mut model = Model::default();

    model.add_token(Token::Unit("Ant".to_string()));

    model.get_token_id(&Token::Unit("Ant".to_string())).unwrap();
}
