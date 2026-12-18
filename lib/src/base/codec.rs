use std::fs::File;
use std::io::{Seek, SeekFrom, Write};

use toml;

use super::model::{Model, ModelMetadata, Token};

pub struct ModelFile {
    model: Model,
    file: File,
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

        let model: Model = Model::default();

        Ok(Self { file, model })
    }

    pub fn get_metadata(&self) -> &ModelMetadata {
        &self.model.metadata
    }

    pub fn get_mut_metadata(&mut self) -> &mut ModelMetadata {
        &mut self.model.metadata
    }

    /// Sync file with model
    pub fn sync_file(&mut self) -> Result<(), CodecError> {
        self.file.set_len(0).or(Err(CodecError::WriteFault))?;
        self.file
            .seek(SeekFrom::Start(0))
            .or(Err(CodecError::WriteFault))?;

        self.file
            .write_all(
                toml::to_string(&self.model)
                    .or(Err(CodecError::SerializationFault))?
                    .as_bytes(),
            )
            .or(Err(CodecError::WriteFault))?;

        Ok(())
    }

    /// Add new token to vocabluary, without syncing
    pub fn add_token(&mut self, token: Token) -> Result<(), CodecError> {
        let try_insert = self
            .model
            .tokens
            .insert_no_overwrite(token, self.get_metadata().tokens_count);

        match try_insert {
            Ok(()) => {
                self.get_mut_metadata().tokens_count += 1;
            }
            _ => {}
        }
        Ok(())
    }
}
