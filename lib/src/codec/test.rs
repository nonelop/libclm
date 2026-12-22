use std::fs;

use crate::data::model::Model;
use super::toml_codec::{load, save};

#[test]
fn toml_save_and_load() {
    let writed_model = Model::default();
    
    save("test.toml", &writed_model).unwrap();
    let loaded_model = load("test.toml").unwrap();
    
    let _ = fs::remove_file("test.toml");
    
    assert_eq!(writed_model, loaded_model)
}