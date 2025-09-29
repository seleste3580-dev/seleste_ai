mod llm;
mod memory;
mod tools;
mod logger;

use llm::query_ollama;
use memory::{store_fact, recall_fact};
use tools::run_shell;
use logger::log_command;

use std::io::{self, Write};

#[tokio::main]
async fn main() {
    println!("seleste@termux:~$ Welcome to Seleste AI. Type your prompt below:");
    println!("Type `exit` to quit, `!shell <cmd>` to run shell commands, `!remember <key>=<value>` to store facts, `!recall <key>` to retrieve them.\n");

    loop {
        print!("seleste> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        if input == "exit" || input == "quit" {
            println!("seleste@termux:~$ Goodbye.");
            break;
        }

        log_command(input); // Log every command

        if input.starts_with("!shell ") {
            let cmd = input.strip_prefix("!shell ").unwrap();
            match run_shell(cmd) {
                Ok(output) => println!("Seleste shell:\n{}", output),
                Err(e) => eprintln!("Shell error: {}", e),
            }
        } else if input.starts_with("!remember ") {
            if let Some((key, value)) = input.strip_prefix("!remember ").unwrap().split_once('=') {
                match store_fact(key.trim(), value.trim()) {
                    Ok(_) => println!("Seleste: Stored `{}` = `{}`", key.trim(), value.trim()),
                    Err(e) => eprintln!("Memory error: {}", e),
                }
            } else {
                println!("Seleste: Use format `!remember key=value`");
            }
        } else if input.starts_with("!recall ") {
            let key = input.strip_prefix("!recall ").unwrap().trim();
            match recall_fact(key) {
                Some(value) => println!("Seleste remembers: `{}` = `{}`", key, value),
                None => println!("Seleste: No memory of `{}`", key),
            }
        } else {
            match query_ollama(input).await {
                Ok(response) => println!("Seleste: {}\n", response),
                Err(e) => eprintln!("LLM error: {}\n", e),
            }
        }
    }
}
