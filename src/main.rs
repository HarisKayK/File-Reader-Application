mod functions;
use functions::{get_file_path, read_file};

fn main() {
    let file_path = get_file_path();
    read_file(&file_path);
}
