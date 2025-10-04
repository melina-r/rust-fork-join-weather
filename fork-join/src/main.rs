use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::thread;
use std::time::Instant;
use crate::file_manager::funcs::{preprocess_files, process_files};

mod file_manager;
mod data_analysis;

fn read_lines(files: Vec<&str>, chunk_size: u64, i: u64) {
    println!("Reading files...");
}

fn main() {

    println!("Hello, world!");
    let start = Instant::now();

    const THREADS: usize = 16;
    let files = vec!["data/meteonet_small.csv"];

    let files_info = preprocess_files(files, THREADS);
    let size = process_files(files_info);

    println!("Total lines read: {}", size);

    let duration = start.elapsed();
    println!("El código tardó: {:?}", duration);
}
