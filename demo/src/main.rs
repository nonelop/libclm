use libclm::codec::binary_codec;
use libclm::prelude::*;

use std::fs;

fn main() {
    let mut model = Model::default();

    let text = fs::read_to_string("assets/asset.txt").unwrap();

    let voc = Vocabulary::from_text(&text, 512);
    let stream = TokensStream::from_text(&text, &voc);

    model.set_vocabulary(voc);

    let connections = ConnectionsMap::from_stream(&stream);
    model.set_connections(connections);

    binary_codec::save("assets/CLM_AI.clm", &model).unwrap();
}
