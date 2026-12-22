#[derive(Debug, PartialEq, Eq)]
pub enum CodecError {
    FileNotFound,
    ReadingError,
    WritingError,
    DeserializeError,
    SerializeError,
}
