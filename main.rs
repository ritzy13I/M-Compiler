use std::io;

use std::fs::File;
use std::io::Read;

use std::io::Write;
use std::process::{Command, Stdio};

mod lexer;
mod AST;
mod LLVM;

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

                let mut tokens = Vec::new();
                tokens = lexer::lex(&content);

                let mut TokenStatements = AST::Program {body : Vec::new()};
                TokenStatements = AST::createAST(&tokens);

                println!("{:?}", TokenStatements);

                let mut script = String::new();
                script = LLVM::createLLVMscript(&TokenStatements);


                // jetzt kommt der langweilige part
                println!("compiling...");

                let mut clang = Command::new(r"C:\Program Files\LLVM\bin\clang.exe").args(["-x", "ir", "-", "-o", "name.exe"]).stdin(Stdio::piped()).spawn().expect("Error");

                if let Some(mut stdin) = clang.stdin.take() {
                    stdin.write_all(script.as_bytes()).expect("Fehler beim Senden des LLVM-Codes an Clang");
                } 

                if let Some(mut stdin) = clang.stdin.take() {
                    stdin
                        .write_all(script.as_bytes()) 
                        .expect("Fehler beim Senden des LLVM-Codes an Clang");
                } 
                let status = clang.wait().expect("Fehler beim Warten auf Clang");

                if status.success() {
                    println!("Erfolg! exe wurde erstellt.");
                }

            }
        } else if command.trim() == "cd" {
            filepath.clear();
            io::stdin().read_line(&mut filepath).unwrap();
        }
    }

    Ok(())
}

// C:\Users\morit\OneDrive\Projekte\Projects\MppExamples\ex1.mpp