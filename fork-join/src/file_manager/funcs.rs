use std::fs::File;
use std::io::{BufRead, BufReader, Seek};
use csv::{Reader, StringRecord};

pub fn read_lines(paths: Vec<&str>, from_byte: u64, size: u64) { //TODO: revisar si empieza desde 0
    println!("Reading files from {} - size {}", from_byte, size);

    
}
