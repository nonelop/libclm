mod connections;
mod tokens;
mod runner;

use connections::connections_ui;
use runner::conversation_ui;
use std::io::{self, Write};
use tokens::tokens_ui;

fn main() {
    ui_clear();
    loop {
        println!(
            "\nCLM Builder pack v0.1.0\n\n[1] Tokenizator\n[2] Connector\n[3] Run model\n\n[q/exit] Exit\n"
        );
        print!("Util number > ");
        io::stdout().flush().unwrap();

        let mut input: String = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        input = input.trim().to_string();

        if input == "exit" || input == "q" {
            break;
        }

        let util_number = input.parse::<u32>().expect("Not a Number");
        router(util_number);
    }
}

fn router(util_number: u32) {
    match util_number {
        1 => {
            tokens_ui();
        }
        2 => {
            connections_ui();
        }
        3 => {
            conversation_ui();
        }
        _ => {
            println!("Unwnown number. Try another");
        }
    }
}

fn ui_clear() {
    print!("\x1b[2J\x1b[H");
    io::stdout().flush().unwrap();
}
