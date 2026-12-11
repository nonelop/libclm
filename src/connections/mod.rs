use crate::tokens::ModelMetadata;
use indicatif::{MultiProgress, ProgressBar, ProgressDrawTarget, ProgressStyle};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::{self, Read, Write};
use std::ops::{Deref, DerefMut};
use toml;

#[derive(Debug)]
pub enum ConnectionsError {
    UnknownToken(String),
}

#[derive(Debug)]
pub struct Connection((u64, f32));

impl Connection {
    pub fn new(dest: u64, weight: f32) -> Self {
        Connection((dest, weight))
    }
    pub fn weight(&self) -> f32 {
        self.0.1
    }
    pub fn dest(&self) -> u64 {
        self.0.0
    }
}

impl Deref for Connection {
    type Target = (u64, f32);

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Connection {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[derive(Serialize, Deserialize, Debug)]
pub struct ConnectionsMap(pub HashMap<u64, HashMap<u64, f32>>);

impl ConnectionsMap {
    pub fn new() -> Self {
        Self(HashMap::new())
    }
    pub fn connect(&mut self, src: u64, connection: Connection) {
        if let Some(connections) = self.get_mut(&src) {
            connections.insert(connection.0.0, connection.0.1);
        } else {
            self.insert(src, HashMap::from([(connection.0.0, connection.0.1)]));
        }
    }
    pub fn get_weight(&self, src: u64, dest: u64) -> Option<f32> {
        Some(*self.get(&src)?.get(&dest)?)
    }
}

impl Deref for ConnectionsMap {
    type Target = HashMap<u64, HashMap<u64, f32>>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for ConnectionsMap {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

pub fn from_text(
    text: &str,
    tokens: &HashMap<String, u64>,
    metadata: ModelMetadata,
) -> ConnectionsMap {
    let mut result = ConnectionsMap::new();

    let tokenized_text = text_to_tokens(text, tokens, metadata).unwrap();

    let pb = ProgressBar::with_draw_target(
        Some(tokenized_text.len() as u64),
        ProgressDrawTarget::stderr_with_hz(2),
    )
    .with_prefix("Build connections");

    pb.set_style(
        ProgressStyle::with_template("{prefix}\n[{bar:40}] {percent}% {eta_precise}")
            .unwrap()
            .progress_chars("#>-"),
    );

    for token_pair in tokenized_text.windows(2) {
        if let Some(src) = result.get_mut(&token_pair[0]) {
            if let Some(conn) = src.get_mut(&token_pair[1]) {
                *conn += 1.0;
            } else {
                result.connect(token_pair[0], Connection::new(token_pair[1], 1.0));
            }
        } else {
            result.connect(token_pair[0], Connection::new(token_pair[1], 1.0));
        }
        pb.inc(1);
    }
    pb.finish();
    result
}

pub fn text_to_tokens(
    text: &str,
    tokens: &HashMap<String, u64>,
    metadata: ModelMetadata,
) -> Result<Vec<u64>, ConnectionsError> {
    let mut result: Vec<u64> = Vec::with_capacity(16384);
    let token_size = metadata.max_token_size;

    let mut i = 0;
    let mut offset = 1;
    let chars: Vec<char> = text.chars().collect();
    while i < chars.len() {
        for idx in (i..(i + token_size as usize).min(chars.len())).rev() {
            offset = idx - i;
            let slice_str: String = chars[i..=idx].iter().collect();
            if let Some(token) = tokens.get(&slice_str) {
                result.push(*token);
                break;
            }
            if idx == i {
                return Err(ConnectionsError::UnknownToken(
                    chars[i..(i + token_size as usize).min(chars.len())]
                        .iter()
                        .collect(),
                ));
            }
        }
        i += offset + 1;
    }
    Ok(result)
}

pub fn connections_ui() {
    println!("== Connector | Build connections for CLM ==");
    print!("Text file > ");
    io::stdout().flush().unwrap();
    let mut text = String::new();
    io::stdin()
        .read_line(&mut text)
        .expect("Failed to read line");

    print!("Tokens file > ");
    io::stdout().flush().unwrap();
    let mut tokens = String::new();
    io::stdin()
        .read_line(&mut tokens)
        .expect("Failed to read line");

    tokens = tokens.trim().to_string();
    text = text.trim().to_string();

    let text_content = fs::read_to_string(&text).expect("Failed to read text");

    let mut tokens_content = String::new();

    fs::File::open(tokens)
        .expect("failed to open file {tokens}")
        .read_to_string(&mut tokens_content);
    let tokens_parsed: HashMap<String, u64> =
        toml::from_str::<HashMap<String, toml::Value>>(&tokens_content)
            .unwrap()
            .remove("tokens")
            .unwrap()
            .try_into()
            .unwrap();
    let metadata: ModelMetadata =
        toml::from_str::<HashMap<String, toml::Value>>(&mut tokens_content)
            .unwrap()
            .remove("metadata")
            .unwrap()
            .try_into()
            .unwrap();

    let result = from_text(&text_content, &tokens_parsed, metadata);
    fs::File::create("connections.toml")
        .expect("failed to create connections.toml")
        .write(
            toml::to_string(&result)
                .expect("Failed to TOML result")
                .as_bytes(),
        );
}
