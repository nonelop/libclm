use libclm::codec::binary_codec;
use libclm::prelude::*;

use std::fs;
use std::io::{self, Write};

fn main() {
    clear_screen();
    print_hello();
    
    loop {
        let input = get_input("Option");
        
        if input == "q" {
            break;
        }
        
        if input == "1" {
            load_and_dialog();
        } else if input == "2" {
            let input = get_input("Path to text");
            
            let try_text = fs::read_to_string(&input);
            let text = match try_text {
                Ok(text) => text,
                Err(e) => {
                    println!("Error: {:?}", e);
                    continue;
                }
            };
            
            let voc = Vocabulary::from_text(&text, 12800);
            let mut conns = ConnectionsMap::from_text(&text, &voc);
            conns.normalize_weights();
            
            let mut model = Model::default();
            model.set_connections(conns);
            model.set_vocabulary(voc);
            
            let name = get_input("Model name");
            model.mut_metadata().set_name(name);
            
            let path_to_save = get_input("Path to save");
            let try_save = binary_codec::save(&path_to_save, &model);
            if let Err(e) = try_save {
                println!("failed to save: {:?}", e)
            }
            
            let is_run = get_input("Run model now [Y or N]");
            if is_run == "Y" {
                run_model(&model);
            }
        }
    }
}

fn load_and_dialog() {
    let input = get_input("Path to model");
    
    let try_model = binary_codec::load(&input);
    match try_model {
        Ok(model) => {
            clear_screen();
            print_banner(&model);
            run_model(&model);
        },
        
        Err(e) => {
            println!("Failed to open model: {:?}", e);
        }
    }
}

fn run_model(model: &Model) {
    loop {
        let input = get_input("Input");
        let gen_stream = TokensStream::from_text(&input, model.vocabulary());
        
        print!("  Model > ");
        io::stdout().flush().unwrap();
        for _ in 0..=100 {
            let token = model.predict_token(&gen_stream);
            print!("{}", model.vocabulary().get_token(token));
        }
    }
}

fn get_input(prefix: &str) -> String {
    let mut input = String::new();
    print!("  {prefix} > ");
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).expect("Failed to read_line");
    input = input.trim().to_string();
    input
}

fn print_hello() {
    println!("  CLM TUI");
    println!("  ┌───────────────────────────────");
    println!("  │");
    println!("  ├─ 1  Run model");
    println!("  ├─ 2  Create model");
    println!("  │");
    println!("  └─ q  Exit");
    println!()
}

fn clear_screen() {
    println!("\x1b[2J\x1b[H");
}

fn print_banner(model: &Model) {
    let name = model
        .metadata()
        .name()
        .map(String::as_str)
        .unwrap_or("unnamed");
    println!();
    println!("   Chain Language Model");
    println!("   ├─ name       : {}", name);
    println!(
        "   ├─ vocab      : {} tokens",
        model.metadata().tokens_count()
    );
    println!(
        "   ├─ max_token  : {} chars",
        model.metadata().max_token_size()
    );
    println!(
        "   └─ conn_map   : {} conns",
        model.connections().connections_count()
    );
    println!("   ──────────────────────────────────────");
    println!();
}
