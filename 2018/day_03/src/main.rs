use std::env;
use std::fs;

fn main() {
    let args: Vec<_> = env::args().collect();
    let file_path = &args[1];

    let file_lines = fs::read_to_string(file_path).unwrap();
    let lines: Vec<_> = file_lines.lines().collect();

    let mut fabric_matrix = vec![vec![vec![0u8; 0]; 1000]; 1000];

    for i in lines {
        println!("{:?}", i);
    }
}
