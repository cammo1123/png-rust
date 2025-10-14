use std::{env, fs};

use png_rust::parser::Parser;

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = parse_config(&args);

    let contents = fs::read(config.file_path)
        .expect("Should have been able to read the file");

    let mut parser = Parser::new(contents);
    parser.scan();

    for chunk in parser.chunks {
        println!("{}", String::from_utf8_lossy(&chunk.chunk_type));
    }
}


struct Config {
    file_path: String,
}

fn parse_config(args: &[String]) -> Config {
    assert!(args.len() > 1, "Must have args");
    let file_path = args[1].clone();


    Config { file_path }
}