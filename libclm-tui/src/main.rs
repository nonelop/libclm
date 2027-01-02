use libclm::benchmark::predicting::predicting_benchmark;
use libclm::codec::binary_codec::*;
use libclm::data::model::TrainConfig;
use libclm::data::*;

use rayon::prelude::*;

use indicatif::{ProgressBar, ProgressDrawTarget, ProgressStyle};

use std::fs;
use std::io::{self, Write};
use std::time::Duration;

fn main() {
    cls();
    hello_message();

    loop {
        let option = get_input("Option");

        if option == "q" {
            cls();
            break;
        }

        if option == "1" {
            let path = get_input("Path to model");
            let model = load(&path);

            let mut model = match model {
                Ok(model) => model,
                Err(e) => {
                    println!("Error: {:?}", e);
                    continue;
                }
            };

            cls();
            model_info(&model);
            run_conversation(&mut model);

            hello_message();
            continue;
        } else if option == "2" {
            cls();
            training_message();
            println!();
            loop {
                let input = get_input("Paths to texts (must be separated by spaces)");
                let paths_to_texts: Vec<&str> = input.split(' ').collect();

                let mut total_text = String::new();

                let mut founded: Vec<String> = Vec::new();

                for path_to_text in paths_to_texts {
                    let try_text = fs::read_to_string(path_to_text);
                    let text = match try_text {
                        Ok(text) => text,
                        Err(e) => {
                            println!("Error while openning file: {e}");
                            continue;
                        }
                    };
                    total_text.push_str(&text);
                    founded.push(path_to_text.to_string());
                }

                let founded_str = if founded.len() > 4 {
                    format!(
                        "{:?} + {} more",
                        founded.iter().take(4).collect::<Vec<&String>>(),
                        founded.len()
                    )
                } else {
                    format!("{:?}", founded)
                };

                println!("Founded files: {}", founded_str);

                let tokens_count_str = get_input("Tokens count");
                let try_tokens_count = tokens_count_str.parse::<usize>();
                let tokens_count = match try_tokens_count {
                    Ok(count) => count,
                    Err(e) => {
                        println!("Cannot parse: {e}\nPlease type a number\n");
                        continue;
                    }
                };

                let name = get_input("Model name");

                let model = threaded_train(
                    &total_text,
                    model::TrainConfig {
                        tokens_count,
                        name: Some(name),
                    },
                );

                let path_to_save = get_input("Path to save");

                if let Err(e) = save(&path_to_save, &model) {
                    println!("Failed to save model: {:?}", e)
                }

                cls();
                hello_message();
                break;
            }
        } else if option == "3" {
            cls();
            benchmarking_message();
            loop {
                println!();
                let path_to_model = get_input("Path to model");

                if path_to_model == "q" {
                    break;
                }

                let try_model = load(&path_to_model);
                let mut model = match try_model {
                    Ok(model) => model,
                    Err(e) => {
                        println!("Error while reading file: {:?}", e);
                        continue;
                    }
                };

                let path_to_exam = get_input("Path to exam text");

                let try_exam = fs::read_to_string(path_to_exam);
                let exam = match try_exam {
                    Ok(exam) => exam,
                    Err(e) => {
                        println!("Error while reading exam: {}", e);
                        continue;
                    }
                };

                let pb = ProgressBar::new_spinner().with_prefix("Benchmarking");
                pb.set_style(
                    ProgressStyle::with_template(" {prefix:.cyan} {spinner} [{elapsed_precise}]")
                        .unwrap(),
                );
                pb.enable_steady_tick(Duration::from_millis(500));

                let result = predicting_benchmark(&exam, &mut model);

                pb.set_style(
                    ProgressStyle::with_template(
                        "{prefix:.cyan} {spinner} [{elapsed_precise}] {msg:.green}",
                    )
                    .unwrap(),
                );
                pb.finish_with_message("Successful");

                println!();
                println!("──────── Results ────────");
                println!("│");
                println!("├ Correctly : {}%", result.correct_percent());
                println!("├ Top 1 weight: {}%", result.top_1_weights_percent());
                println!("├ Top 5 weight: {}%", result.top_5_weights_percent());
                println!();

                let _ = get_input("Press Enter to back");
                hello_message();
                break;
            }
        } else {
            println!("Unknown option");
        }
    }
}

fn threaded_train(text: &str, config: TrainConfig) -> Model {
    let pb = ProgressBar::new_spinner();
    pb.set_style(
        ProgressStyle::with_template(" {prefix:.cyan} {spinner} [{elapsed_precise}] {msg}")
            .unwrap(),
    );

    pb.set_draw_target(ProgressDrawTarget::stderr_with_hz(1));
    pb.set_prefix("Training");
    pb.enable_steady_tick(Duration::from_millis(500));

    pb.set_message("Build vocabulary");
    let vocabulary = Vocabulary::from_text(text, config.tokens_count);

    let chars: Vec<char> = text.par_chars().collect();

    pb.set_message("Build connections");
    let mut connections = chars
        .par_chunks(500)
        .map(|chunk| ConnectionsMap::from_text(&chunk.iter().collect::<String>(), &vocabulary))
        .reduce(ConnectionsMap::default, |mut a, map| {
            a.apply_connections(&map);
            a
        });

    connections.normalize_weights();

    let mut model = Model::default();
    model.set_vocabulary(vocabulary);
    model.set_connections(connections);
    model
        .mut_metadata()
        .set_name(config.name.unwrap_or("Unnamed".to_string()));

    pb.set_style(
        ProgressStyle::with_template("{spinner} {prefix} [{elapsed_precise}] {msg:.green}")
            .unwrap(),
    );
    pb.finish_with_message("Successful");

    model
}

fn run_conversation(model: &mut Model) {
    println!("/q to exit");
    let mut gen_stream = TokensStream::default();

    loop {
        println!();
        let input = get_input("Message");
        println!();

        if input == "/q" {
            break;
        }

        gen_stream.extend(TokensStream::from_text(&input, model.vocabulary()).iter());

        print!(" Model > ");
        io::stdout().flush().unwrap();

        let to_generate = 256;

        let now = std::time::SystemTime::now();

        for _ in 0..=to_generate {
            let id = model.process(&gen_stream);
            let token = model.vocabulary().get_token(id);

            print!("{}", token);
            io::stdout().flush().unwrap();

            gen_stream.push(id);
        }

        let elapsed = now.elapsed().unwrap().as_secs_f32();
        println!(
            "\n\n[{} tokens in {} secs] {} t / s",
            to_generate,
            elapsed,
            to_generate as f32 / elapsed
        );

        println!()
    }
}

fn get_input(prefix: &str) -> String {
    let mut input = String::new();

    print!(" {prefix}  > ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input = input.trim().to_string();

    input
}

fn cls() {
    print!("\x1b[2J\x1b[H");
    io::stdout().flush().unwrap();
}

fn hello_message() {
    println!();
    println!("──────── CLM Studio ────────");
    println!("│");
    println!("├ 1. Run model");
    println!("├ 2. Train model");
    println!("├ 3. Benchmark model");
    println!("│");
    println!("├ q. Quit");
    println!();
}

fn model_info(model: &Model) {
    println!();
    println!("──────── Model ────────");
    println!("│");
    println!(
        "├ Name: {}",
        model.metadata().name().unwrap_or(&"Unnamed".to_string())
    );
    println!("│");
    println!(
        "├ Vocabulary: {} tk / {} max_tk",
        model.vocabulary().tokens_count(),
        model.metadata().max_token_size()
    );
    println!(
        "├ Connections: {} weights",
        model.connections().connections_count()
    );
    println!();
}

fn training_message() {
    println!();
    println!("──────── Training ────────");
}

fn benchmarking_message() {
    println!();
    println!("──────── Benchmarking ────────");
}
