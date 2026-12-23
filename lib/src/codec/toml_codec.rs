use std::fs;
use std::io::ErrorKind as IOErrorKind;

use crate::data::{Model, errors::CodecError};

use toml::{self, de::Error as TomlError};

pub fn load(path: &str) -> Result<Model, CodecError> {
    let try_load_string = fs::read_to_string(path);

    let load_string = match try_load_string {
        Ok(load_string) => load_string,
        Err(e) => match e.kind() {
            IOErrorKind::NotFound => {
                return Err(CodecError::FileNotFound);
            }
            _ => {
                return Err(CodecError::ReadingError(Box::new(e)));
            }
        },
    };

    let try_load_toml: Result<Model, TomlError> = toml::from_str(&load_string);
    match try_load_toml {
        Ok(result) => Ok(result),
        Err(e) => Err(CodecError::DeserializeError(Box::new(e))),
    }
}

pub fn save(path: &str, model: &Model) -> Result<(), CodecError> {
    let try_to_string = toml::to_string(model);

    let to_string = match try_to_string {
        Ok(to_string) => to_string,
        Err(e) => {
            return Err(CodecError::SerializeError(Box::new(e)));
        }
    };

    let try_save = fs::write(path, to_string);
    if let Err(e) = try_save {
        return Err(CodecError::WritingError(Box::new(e)));
    }

    Ok(())
}
