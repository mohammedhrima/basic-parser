use std::fmt;
use std::fs::File;
use std::io::{ self, Read, Write };
use std::iter::Peekable;
use std::process::Command;
use std::str::Chars;

fn cli() {
    println!("========================================");
    let mut input = String::new();

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        input.clear();
        match io::stdin().read_line(&mut input) {
            Ok(0) => {
                break;
            }
            Ok(_) => {
                let cmd = input.trim();
                match cmd {
                    "hello" => {
                        println!("hey");
                    }
                    _ => {
                        let status = if cfg!(target_os = "windows") {
                            Command::new("cmd").args(["/C", cmd]).status()
                        } else {
                            Command::new("sh").args(["-c", cmd]).status()
                        };
                        if let Err(e) = status {
                            eprintln!("Failed to execute: {e}");
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                break;
            }
        }
    }
}

enum Token {
    Identifier(String),
    String(String),
    Number(i64),
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Token::Identifier(s) => write!(f, "id  [{s}]"),
            Token::String(s) => write!(f, "Str [{s}]"),
            Token::Number(n) => write!(f, "Num [{n}]"),
        }
    }
}

fn read_while(chars: &mut Peekable<Chars<'_>>, first: char, pred: impl Fn(char) -> bool) -> String {
    let mut s = String::from(first);
    while let Some(&c) = chars.peek() {
        if !pred(c) {
            break;
        }
        s.push(c);
        chars.next();
    }
    return s;
}

fn tokenize(source: &str) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut chars = source.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            c if c.is_whitespace() => {}

            '"' => {
                let mut value = String::new();
                while let Some(next) = chars.next() {
                    if next == '"' {
                        break;
                    }
                    value.push(next);
                }
                tokens.push(Token::String(value));
            }

            'a'..='z' | 'A'..='Z' | '_' => {
                let value = read_while(&mut chars, c, |c| (c.is_alphanumeric() || c == '_'));
                tokens.push(Token::Identifier(value));
            }

            '0'..='9' => {
                let value = read_while(&mut chars, c, |c| c.is_ascii_digit());
                match value.parse::<i64>() {
                    Ok(n) => tokens.push(Token::Number(n)),
                    Err(e) => eprintln!("invalid number `{value}`: {e}"),
                }
            }

            _ => eprintln!("Unexpected character: {c}"),
        }
    }

    return tokens;
}

fn main() {
    let mut content = String::new();
    match File::open("./config.txt") {
        Ok(mut file) => {
            if let Err(e) = file.read_to_string(&mut content) {
                eprintln!("failed to read file: {e}");
                return;
            }
        }
        Err(e) => {
            eprintln!("failed to open file: {e}");
            return;
        }
    }

    for token in tokenize(&content) {
        println!("{token}");
    }
}
