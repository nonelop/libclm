use libclm::codec::binary_codec;
use libclm::prelude::*;

use std::fs;
use std::io::{self, Write};

fn main() {
    let mut model = Model::default();

    let text = fs::read_to_string("assets/asset.txt").unwrap();

    let voc = Vocabulary::from_text(&text, 5096);
    let stream = TokensStream::from_text(&text, &voc);

    model.set_vocabulary(voc);

    let mut connections = ConnectionsMap::from_stream(&stream);
    connections.normalize_weights();
    model.set_connections(connections);

    binary_codec::save("assets/CLM_AI.clm", &model).unwrap();
    
    model.mut_metadata().set_name("Almond 0.1".to_string());
    
    println!("\x1b[2J\x1b[H");
    print_banner(&model);

    let mut input = String::new();
    print!("[INPUT] > ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).unwrap();
    input = input.trim().to_string();

    let mut gen_stream = TokensStream::from_text(&input, model.vocabulary());
    
    print!("[MODEL] > ");
    io::stdout().flush().unwrap();

    for _ in 0..=150 {
        let token = model.predict_token(&gen_stream);
        gen_stream.push(token);
        
        print!("{}", model.vocabulary().get_token(token).unwrap());
        io::stdout().flush().unwrap();
    }
}

fn print_banner(model: &Model) {
    let name = model.metadata().name().map(String::as_str).unwrap_or("unnamed");
    println!();
    println!("   Chain Language Model");
    println!("   ├─ name       : {}", name);
    println!("   ├─ vocab      : {} tokens", model.metadata().tokens_count());
    println!("   └─ max token  : {} chars", model.metadata().max_token_size());
    println!("   ──────────────────────────────────────");
    println!();
}