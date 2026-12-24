use std::fs;

use super::binary_codec::{load, save};
use crate::data::*;

#[test]
fn binary_save_load() {
    let mut model = Model::default();
    let voc = Vocabulary::from_text("Hello, World!", 10);
    let conns = ConnectionsMap::from_stream(&TokensStream::from_text("Hello, World!", &voc), None);

    model.set_vocabulary(voc);
    model.set_connections(conns);
    model.mut_metadata().set_name("Test".to_string());

    save("test.clm", &model).unwrap();

    let loaded_model = load("test.clm").unwrap();

    fs::remove_file("test.clm").unwrap();

    assert_eq!(model, loaded_model);
    assert_eq!(model.connections(), loaded_model.connections());
    assert_eq!("Test", loaded_model.metadata().name().unwrap())
}
