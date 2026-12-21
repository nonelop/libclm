use libclm::base::{codec::ModelFile};
use libclm::generation::Generator;
use libclm::tokens::{TokensVocabulary, TokensStream};

use std::fs;
use std::io::{self, Write};

fn main() {
    let mut model = ModelFile::new("model.toml").expect("Failed to create model file");

    let text = fs::read_to_string("assets/asset.txt").unwrap();

    let voc = TokensVocabulary::from_text(&text, 64);
    model.set_vocabulary(voc);
    model.sync_file().expect("Failed to sync file");
    let stream = TokensStream::from_text(&text, &model);
    model.set_connections_map_from_stream(&stream).unwrap();

    model.sync_file().expect("Failed to sync file");

    for _ in 0..10 {
        let next = model.predict_next(&stream).unwrap();

        print!("{:?}", next);
        io::stdout().flush().unwrap();
    }
}
