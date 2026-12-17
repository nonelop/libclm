use std::fs::File;
use std::io::{Seek, SeekFrom, Write};

use bimap::BiMap;
use toml::{self, Table, Value};

use super::model::{ModelMetadata, Token};

pub struct ModelFile {
    file: File,
    table: Table,
}

#[derive(Debug)]
pub enum CodecError {
    WriteFault,
    FileCreationFault,
    DeserializationFault,
    SerializationFault,
    NoSuchTable,
}

impl ModelFile {
    /// Creates new file with given name (in TOML format) and new table with synced content
    pub fn new(file_name: &str) -> Result<Self, CodecError> {
        let init_state: String = format!(
            "[metadata]\n{}\n\n[tokens]\n\n[connections]",
            toml::to_string(&ModelMetadata::default()).or(Err(CodecError::SerializationFault))?
        );

        let mut file = File::create(file_name).or(Err(CodecError::FileCreationFault))?;

        file.write_all(init_state.as_bytes())
            .or(Err(CodecError::WriteFault))?;

        let table: Table = toml::from_str(&init_state).or(Err(CodecError::DeserializationFault))?;

        Ok(Self { file, table })
    }

    /// Sync file with table
    pub fn sync_file(&mut self) -> Result<(), CodecError> {
        self.file.set_len(0).or(Err(CodecError::WriteFault))?;
        self.file
            .seek(SeekFrom::Start(0))
            .or(Err(CodecError::WriteFault))?;

        self.file
            .write_all(
                toml::to_string(&self.table)
                    .or(Err(CodecError::SerializationFault))?
                    .as_bytes(),
            )
            .or(Err(CodecError::WriteFault))?;

        Ok(())
    }

    /// Add new token to vocabluary, without syncing
    pub fn add_token(&mut self, token: Token) -> Result<(), CodecError> {
        let raw_metadata = self
            .table
            .remove("metadata")
            .ok_or(CodecError::NoSuchTable)?;
        let mut metadata: ModelMetadata =
            Value::try_into(raw_metadata).or(Err(CodecError::DeserializationFault))?;

        metadata.tokens_count += 1;

        let raw_tokens = self.table.remove("tokens").ok_or(CodecError::NoSuchTable)?;
        let mut tokens: BiMap<Token, u64> =
            Value::try_into(raw_tokens).or(Err(CodecError::DeserializationFault))?;

        tokens.insert(token, metadata.tokens_count);

        self.table.insert(
            "metadata".to_string(),
            Value::try_from(metadata).or(Err(CodecError::SerializationFault))?,
        );
        self.table.insert(
            "tokens".to_string(),
            Value::try_from(tokens).or(Err(CodecError::SerializationFault))?,
        );

        Ok(())
    }
}
