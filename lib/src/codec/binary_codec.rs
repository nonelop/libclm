use std::fs;

use postcard;

use crate::data::{Model, errors::CodecError};

pub fn load(path: &str) -> Result<Model, CodecError> {
    let bytes = fs::read(path).map_err(|e| CodecError::WritingError(Box::new(e)))?;

    let model: Model =
        postcard::from_bytes(&bytes).map_err(|e| CodecError::DeserializeError(Box::new(e)))?;

    Ok(model)
}

pub fn save(path: &str, model: &Model) -> Result<(), CodecError> {
    let bytes =
        postcard::to_allocvec(model).map_err(|e| CodecError::SerializeError(Box::new(e)))?;

    fs::write(path, bytes).map_err(|e| CodecError::WritingError(Box::new(e)))?;

    Ok(())
}
