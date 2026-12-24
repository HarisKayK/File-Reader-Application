use std::env;
use std::fs;
use std::io::{BufRead, BufReader};

fn main() {
    let file_path = get_file_path();
    read_file(&file_path);
}

fn get_file_path() -> String {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        panic!("Please provide a file path as an argument.");
    }
    args[1].clone()
}

fn read_file(path: &String) {
    let expected_file = fs::File::open(path);
    match expected_file {
        Ok(file) => {
            let reader = BufReader::new(file);
            for (i, line) in reader.lines().enumerate() {
                match line {
                    Ok(line) => println!("{}  {}", i + 1, line),
                    Err(error) => {
                        panic!("Error reading line: {}", error)
                    }
                }
            }
        }
        Err(err) => match err.kind() {
            std::io::ErrorKind::NotFound => {
                panic!("File not found: {}", err);
            }
            std::io::ErrorKind::PermissionDenied => {
                panic!("File access denied: {}", err);
            }
            _ => {
                panic!("Error opening file: {}", err);
            }
        },
    };
}
