use std::env;
use std::fs;
use std::io::{BufRead, BufReader};

fn main() {
    let args: Vec<String> = env::args().collect();
    let file_path = &args[1].to_string();

    let expected_file = fs::File::open(file_path);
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
