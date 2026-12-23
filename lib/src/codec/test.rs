use std::fs;

use super::binary_codec::{load, save};
use crate::data::*;

#[test]
fn binary_save_load() {
    let mut model = Model::default();
    let voc = Vocabulary::from_text("Hello, World!", 10);
    model.set_vocabulary(voc);

    save("test.clm", &model).unwrap();

    let loaded_model = load("test.clm").unwrap();

    fs::remove_file("test.clm").unwrap();

    assert_eq!(model, loaded_model)
}
