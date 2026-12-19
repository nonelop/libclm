use libclm::base::{codec::ModelFile, model::TokensStream};
use libclm::generation::Generator;

fn main() {
    let mut model = ModelFile::new("model.toml").expect("Failed to create model file");

    let text = "Chain Language Models are cool thing";

    let stream = TokensStream::from_text(text).with_eof();

    for t in stream.iter() {
        model.add_token(t.clone())
    }

    model.set_connections_map_from_stream(&stream).unwrap();

    model.sync_file().expect("Failed to sync file");

    let next = model.predict_next(&stream);

    println!("{}", next)
}
