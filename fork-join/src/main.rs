use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::time::Instant;
use crate::file_manager::funcs::preprocess_files;

mod file_manager;




fn read_lines(files: Vec<&str>, chunk_size: u64, i: u64) {
    println!("Reading files...");
}

fn main() {

    println!("Hello, world!");
    let start = Instant::now();

    const THREADS: usize = 3;
    let files = vec!["data/prueba_a.csv", "data/prueba_b.csv", "data/prueba_c.csv"];

    let files_info = preprocess_files(files, THREADS);
    for thread in 0..THREADS {
        println!("Thread {:?}", thread);
        for file in &files_info[thread] {
            println!("File: {:?} - start: {:?} - end: {:?}", file.path, file.start_byte, file.end_byte);
        }
    }

    let duration = start.elapsed();
    println!("El código tardó: {:?}", duration);
}
