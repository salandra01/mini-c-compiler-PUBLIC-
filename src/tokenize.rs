/*
tokenize.rs
- Tokenize a given c# file(s) for the parser;
    The different separators and types are found in include.rs
*/

#![allow(non_snake_case)]
use std::env;
use std::fs;

use crate::includes;

pub fn CLI_FileInput() -> String {
    let args: Vec<String> = env::args().collect();

    // Check for correct number of arguments
    if args.len() < 2 {
        eprintln!("Usage: cargo run -- <filepath>");
        std::process::exit(1);
    }

    // Returns file path
    return args[1].clone();
}

pub fn Tokenize(filepath: String) -> Vec<includes::Token> {
    let contents: String = fs::read_to_string(&filepath)
        .expect("Failed to read the file");

    let mut tokens: Vec<includes::Token> = vec![];
    let mut buffer = String::new();
    let mut characters = contents.chars().peekable();

    while let Some(current_char) = characters.next() {
        if let Some(&next_char) = characters.peek() {
            let combined = format!("{}{}", current_char, next_char);
            if includes::IsMulti_CharSymbol(&combined) {
                if !buffer.is_empty() {
                    tokens.push(Emit_Token(&buffer));
                    buffer.clear();
                }
                tokens.push(includes::Token::Symbol(combined));
                characters.next(); // consume second part
                continue;
            }
        }

        if includes::IsSymbol(current_char) {
            if !buffer.is_empty() {
                tokens.push(Emit_Token(&buffer));
                buffer.clear();
            }
            tokens.push(includes::Token::Symbol(current_char.to_string()));
        } else if current_char.is_whitespace() {
            if !buffer.is_empty() {
                tokens.push(Emit_Token(&buffer));
                buffer.clear();
            }
        } else {
            buffer.push(current_char);
        }
    }

    if !buffer.is_empty() {
        tokens.push(Emit_Token(&buffer));
    }

    return tokens
}

fn Emit_Token(token: &str) -> includes::Token {
    if includes::IsNumber(&token) {
        return includes::Token::Number(token.to_string());
    }
    else if includes::IsKeyword(&token) {
        return includes::Token::Keyword(token.to_string());
    }
    else {
        return includes::Token::Identifer(token.to_string());
    }
}