use libclm::base::{codec::ModelFile, model::TokensStram};

fn main() {
    let mut model = ModelFile::new("model.toml").expect("Failed to create model file");

    let stream = TokensStram::from_text("Hello,, ,,world");

    for t in &*stream {
        model.add_token(t.clone()).expect("Failed to add token");
    }
    model.sync_file().expect("Failed to sync file");

    println!("{:?}", stream)
}
