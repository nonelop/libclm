use std::error::Error;

#[derive(Debug)]
pub enum CodecError {
    FileNotFound,
    ReadingError(Box<dyn Error>),
    WritingError(Box<dyn Error>),
    DeserializeError(Box<dyn Error>),
    SerializeError(Box<dyn Error>),
}
