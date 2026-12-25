use std::io;

use std::fs::File;
use std::io::Read;

mod lexer;
mod AST;

fn main() -> std::io::Result<()> {
    println!("M++ Terminal: ");

    let mut command = String::new();
    let mut filepath = String::from("invalid");
    let mut content = String::new();

    loop {
        command.clear();
        io::stdin().read_line(&mut command).unwrap();

        if command.trim() == "quit" {
            break;
        } else if command.trim() == "build" {
            if filepath == "invalid" {
                println!("File Path is invalid!");
            } else {
                let cleanpath = filepath.trim().trim_matches('"');

                println!("Opening File: {:?}", cleanpath);

                let mut file = File::open(cleanpath)?;
                file.read_to_string(&mut content)?;

                let tokens = Vec::new();
                tokens = lexer::lex(&content);

            }
        } else if command.trim() == "cd" {
            filepath.clear();
            io::stdin().read_line(&mut filepath).unwrap();
        }
    }

    Ok(())
}