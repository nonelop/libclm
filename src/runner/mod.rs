use crate::connections::{ConnectionsError, ConnectionsMap, text_to_tokens};
use crate::tokens::ModelMetadata;
use indicatif::ProgressBar;
use rand::Rng;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use toml::{self, Value};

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

        let pb = ProgressBar::new_spinner();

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
            id_token = raw
                .into_iter()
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
        pb.finish();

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
                let tokenized = text_to_tokens(&input, &token_id, metadata).unwrap();
                print!("[OUT] : ");
                io::stdout().flush().unwrap();
                let mut generation_buf: String = String::from(input);

                for _ in 0..100 {
                    let token = next_token(&tokenized, &connections);
                    print!("{}", id_token.get(&token).unwrap());
                    io::stdout().flush().unwrap();
                    generation_buf.push_str(id_token.get(&token).unwrap());
                }
                println!("");
            }
        }
        break;
    }
}

fn next_token(input: &Vec<u64>, connections: &ConnectionsMap) -> u64 {
    let mut rng = rand::thread_rng();

    let mut ctx_weights: HashMap<u64, f32> = HashMap::new();

    for tok in input {
        if let Some(map) = connections.get(tok) {
            for (conn_tok, conn_weight) in map {
                if let Some(ctx_conn) = ctx_weights.get_mut(conn_tok) {
                    *ctx_conn += conn_weight;
                } else {
                    ctx_weights.insert(*conn_tok, *conn_weight);
                }
            }
        }
    }

    if let Some(map) = connections.get(input.last().unwrap()) {
        ctx_weights.retain(|ctx_t, _| map.contains_key(ctx_t));

        let map: HashMap<u64, f32> = map
            .into_iter()
            .map(|(map_t, map_w)| (*map_t, *map_w + ctx_weights.get(map_t).unwrap()))
            .collect();

        let total_sum: f32 = map.values().sum();

        let mut target_weight = rng.gen_range(total_sum / 1.1..=total_sum);

        for (tkn, weight) in map {
            target_weight -= weight;
            if target_weight <= 0.0 {
                return tkn;
            }
        }
        unreachable!();
    } else {
        return 0;
    }
}
