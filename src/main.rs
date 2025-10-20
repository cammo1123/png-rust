use std::{env, fs};

use png_rust::{parser::Parser, stream_ops::read_num};

fn main() {
    let args: Vec<String> = env::args().collect();
    let config = parse_config(&args);

    let contents = fs::read(config.file_path)
        .expect("Should have been able to read the file");

    let mut parser = Parser::new(contents);
    parser.scan();

    let i_hdr = parser.chunks.get(0)
        .expect("Must have at least one chunk");
    assert!(i_hdr.chunk_type_str == "IHDR", "First chunk must be an IHDR");
    assert!(i_hdr.chunk_data.is_some());

    if let Some(data) = &i_hdr.chunk_data {
        let mut offset = 0;
        let width: u32 = read_num(&data, &mut offset).expect("IHDR must must have a width");
        let height: u32 = read_num(&data, &mut offset).expect("IHDR must must have a height");
        let bit_depth: u8 = read_num(&data, &mut offset).expect("IHDR must must have a bit depth");
        let colour_type: u8 = read_num(&data, &mut offset).expect("IHDR must must have a colour type");
        let compression_method: u8 = read_num(&data, &mut offset).expect("IHDR must must have a compression method");
        let filter_method: u8 = read_num(&data, &mut offset).expect("IHDR must must have a filter method");
        let interlace_method: u8 = read_num(&data, &mut offset).expect("IHDR must must have a interlace method");

        println!("size: {} x {} ", width, height);
        println!("bit depth: {}", bit_depth);
        println!("color type: {}", colour_type);
        println!("compression method: {}", compression_method);
        println!("filter method: {}", filter_method);
        println!("interlace method: {}", interlace_method);
    }
        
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