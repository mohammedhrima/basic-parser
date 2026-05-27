use std::env;

#[path = "./file.rs"]
mod file_handler;

fn main() {
    let args: Vec<String> = env::args().collect();

    let path = match args.get(1) {
        Some(_) =>{},
        None => {
            eprintln!("required argument");
            return;
        }
    };

    match file_handler::read_file(&args[1]) {
        Ok(_) => {
            println!("file opened succefuly");
        }
        Err(e) => {
            eprintln!("Error: {e}");
        }
    };
}
