use std::fs::File;
use std::io::{BufRead, BufReader, Read};

pub struct PpmImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

pub fn load_image(path: &str) -> PpmImage {
    let file = File::open(path).unwrap();
    let mut reader = BufReader::new(file);

    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    line.clear();

    reader.read_line(&mut line).unwrap(); // dimensions
    let dims: Vec<&str> = line.trim().split_whitespace().collect();
    let width: u32 = dims[0].parse().unwrap();
    let height: u32 = dims[1].parse().unwrap();
    line.clear();

    reader.read_line(&mut line).unwrap();

    let mut pixels = Vec::new();
    reader.read_to_end(&mut pixels).unwrap();

    PpmImage {
        width,
        height,
        pixels,
    }
}
