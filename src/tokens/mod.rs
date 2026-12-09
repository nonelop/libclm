use indicatif::{MultiProgress, ProgressBar, ProgressDrawTarget, ProgressStyle};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs;
use std::io::{self, Write};
use std::thread;
use toml;

#[derive(Serialize, Deserialize, Clone, Copy)]
pub struct ModelMetadata {
    pub max_token_size: u64,
}

pub fn from_text(text: &str) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();

    thread::scope(|s| {
        let m = MultiProgress::new();

        let mclone = m.clone();
        let chars = s.spawn(|| extract_chars(text, mclone));

        let mclone = m.clone();
        let pairs = s.spawn(|| extract_pairs(text, mclone));

        result.extend(chars.join().unwrap());
        result.extend(pairs.join().unwrap());
    });
    result
}

/// Return Vec of unique chars which text contains
fn extract_chars(text: &str, mbar: MultiProgress) -> Vec<String> {
    let mut chars: HashSet<String> = HashSet::with_capacity(1024);

    let pb = mbar.add(
        ProgressBar::with_draw_target(
            Some(text.chars().count() as u64),
            ProgressDrawTarget::stderr_with_hz(2),
        )
        .with_prefix("Chars"),
    );

    pb.set_style(
        ProgressStyle::with_template("{prefix}\n[{bar:40}] {percent}% {eta_precise}")
            .unwrap()
            .progress_chars("#>-"),
    );

    for c in text.chars() {
        chars.insert(c.to_string());
        pb.inc(1)
    }
    pb.finish();
    Vec::from_iter(chars)
}

/// Return Vec of unique char pairs from text, filtred by frequency
fn extract_pairs(text: &str, mbar: MultiProgress) -> Vec<String> {
    let mut pairs: HashSet<String> = HashSet::with_capacity(16384);

    let pb = mbar.add(
        ProgressBar::with_draw_target(
            Some(text.chars().count() as u64),
            ProgressDrawTarget::stderr_with_hz(2),
        )
        .with_prefix("Pairs"),
    );

    pb.set_style(
        ProgressStyle::with_template("{prefix}\n[{bar:40}] {percent}% {eta_precise}")
            .unwrap()
            .progress_chars("#>-"),
    );

    let chars: Vec<char> = text.chars().collect();

    for pair in chars.windows(2) {
        pairs.insert(format!("{}{}", pair[0], pair[1]));
        pb.inc(1);
    }
    pb.finish();
    Vec::from_iter(pairs)
}

fn push_tokens_to_toml(tokens: Vec<String>, out_path: &str) -> Result<(), Box<dyn Error>> {
    let mut enumerated: HashMap<u64, String> = HashMap::with_capacity(32768);
    let mut token_ids: HashMap<String, u64> = HashMap::with_capacity(32768);

    let mut max_token_size = 0;

    for (index, token) in tokens.into_iter().enumerate() {
        if token.chars().count() > max_token_size {
            max_token_size = token.chars().count();
        }

        enumerated.insert(index as u64, token.clone());
        token_ids.insert(token, index as u64);
    }

    let metadata = ModelMetadata {
        max_token_size: max_token_size as u64,
    };
    let mut metadata_header: HashMap<String, ModelMetadata> = HashMap::new();

    let mut enumerated_header: HashMap<String, HashMap<u64, String>> = HashMap::new();
    let mut token_ids_header: HashMap<String, HashMap<String, u64>> = HashMap::new();

    metadata_header.insert("metadata".to_string(), metadata);
    enumerated_header.insert("ids".to_string(), enumerated);
    token_ids_header.insert("tokens".to_string(), token_ids);

    let mut result_file = fs::File::create(out_path)?;

    result_file.write_all(toml::to_string(&metadata_header)?.as_bytes())?;
    result_file.write_all(toml::to_string(&enumerated_header)?.as_bytes())?;
    result_file.write_all(toml::to_string(&token_ids_header)?.as_bytes())?;

    println!("Saved to {out_path}");

    Ok(())
}

pub fn tokens_ui() {
    let mut input_file: String = String::new();
    let mut output_file: String = String::new();
    let result: Vec<String>;

    println!("== Tokenizator | Parse text to CLM tokens ==\n");

    loop {
        print!("File to tokenize > ");
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut input_file)
            .expect("Failed to read line");

        print!("\nOutput file > ");
        io::stdout().flush().unwrap();
        io::stdin()
            .read_line(&mut output_file)
            .expect("Failed to read line");

        output_file = output_file.trim().to_string();
        input_file = input_file.trim().to_string();

        let text = match fs::read_to_string(&input_file) {
            Ok(content) => content,
            Err(e) => {
                println!("An error while reading input file: {e}\nTry again.");
                continue;
            }
        };

        if !output_file.ends_with(".toml") {
            println!("Output file format must be .toml");
        }

        println!("\n\nStart tokenization.");
        result = from_text(&text);
        break;
    }
    let try_save = push_tokens_to_toml(result, &output_file);

    match try_save {
        Err(e) => {
            println!("An error while saving tokens to output file: {e}\nTry again.");
        }
        Ok(()) => {}
    }
}
