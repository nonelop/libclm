use crate::connections::{ConnectionsMap, ConnectionsError, text_to_tokens};
use crate::tokens::ModelMetadata;
use std::fs;
use std::io::{self, Write};
use std::collections::HashMap;
use toml::{self, Value};
use serde::Deserialize;
use rand::Rng;

pub fn conversation_ui() {
    println!("== CLM Runner ==\n");

    loop {
        let mut tokens_path = String::new();
        let mut connections_path = String::new();

        print!("Tokens file > ");
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut tokens_path)
            .expect("Failed to read line");

        print!("Connections file > ");
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut connections_path)
            .expect("Failed to read line");

        tokens_path = tokens_path.trim().to_string();
        connections_path = connections_path.trim().to_string();

        let token_id: HashMap<String, u64>;
        let id_token: HashMap<u64, String>;
        let metadata: ModelMetadata;

        if let Ok(tokens_content) = fs::read_to_string(&tokens_path) {
            let mut root = toml::from_str::<toml::Table>(&tokens_content).unwrap();

            let value = root.remove("tokens").unwrap();
            token_id = Value::try_into::<HashMap<String, u64>>(value).unwrap();

            let value = root.remove("ids").unwrap();
            let raw = Value::try_into::<HashMap<String, String>>(value).unwrap();
            id_token = raw.into_iter()
                .map(|(idx, tkn)| (idx.parse::<u64>().unwrap(), tkn))
                .collect();

            let value = root.remove("metadata").unwrap();
            metadata = Value::try_into::<ModelMetadata>(value).unwrap();
        } else {
            println!("Failed to read {tokens_path}. Is file exists?");
            continue;
        }

        let connections: ConnectionsMap;

        if let Ok(connections_content) = fs::read_to_string(&connections_path) {
            connections = toml::from_str(&connections_content).unwrap();
        } else {
            println!("Failed to read {connections_path}. Is file exists?");
            continue;
        }

        println!("\n== Conversation | /q to exit ==\n");

        loop {
            let mut input = String::new();

            print!("[MSG] > ");
            io::stdout().flush().unwrap();
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");

            input = input.trim().to_string();

            if input == "/q".to_string() {
                break;
            } else if input.is_empty() {
                input = "\n".to_string(); 
            } else {
                print!("[OUT] : ");
                io::stdout().flush().unwrap();
                for _ in 0..100 {
                    let tokenized = text_to_tokens(&input, &token_id, metadata).unwrap();
                    let token = next_token(tokenized, &connections);
                    print!("{}", id_token.get(&token).unwrap());
                    io::stdout().flush().unwrap();
                    input.push_str(id_token.get(&token).unwrap());
                }
                println!("");
            }
        }
        break;
    }
}

fn next_token(input: Vec<u64>, connections: &ConnectionsMap) -> u64 {
    let mut rng = rand::thread_rng();

    if let Some(map) = connections.get(input.last().unwrap()) {
        let weights_sum: f32 = map.values().sum();
        let mut target_weight = rng.gen_range(weights_sum / 1.1..=weights_sum);

        for (tkn, weight) in map {
            target_weight -= weight;
            if target_weight <= 0.0 {
                return *tkn;
            }
        }
        unreachable!();
    } else {
        return 0;
    }
}
