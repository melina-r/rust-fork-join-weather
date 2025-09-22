use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::time::Instant;

mod file_manager;

#[derive(Debug)]
struct FileParameters {
    path: String,
    size: usize,
    start_byte: u64,
    end_byte: u64,
}

fn preprocess_files(files: Vec<&str>, cant_threads: usize) -> Vec<Vec<FileParameters>> {
    let mut files_info: Vec<FileParameters> = Vec::with_capacity(files.len());
    let mut total_size = 0;

    for file in files {
        if let Ok(f) = File::open(file) {
            let size = if let Ok(metadata) = f.metadata() {
                metadata.len() as usize
            } else {
                continue;
            };
            total_size += size;
            let file_info = FileParameters{path: file.to_string(), size, start_byte: 0, end_byte: 0 };
            files_info.push(file_info);
        }
    }

    let chunk_size = total_size / cant_threads;
    println!("Total size: {} - Chunk size {}", total_size, chunk_size);
    let mut files_threads: Vec<Vec<FileParameters>> = Vec::with_capacity(cant_threads);
    let mut current_file_index = 0;
    let mut offset = 0;
    for i in 0..cant_threads {
        let mut size = 0;
        let mut files_to_process: Vec<FileParameters> = Vec::new();
        while size < chunk_size {
            let mut file = FileParameters{path:files_info[current_file_index].path.clone(), size:files_info[current_file_index].size, start_byte: 0, end_byte: 0};
            let current_file_size = file.size - offset;
            file.start_byte = offset as u64;
            if current_file_size + size <= chunk_size {
                file.end_byte = file.size as u64;
                files_to_process.push(file);
                current_file_index += 1;
                offset = 0;
                size += current_file_size;
            } else {
                let bytes_to_process = chunk_size - size;
                if i < cant_threads - 1 {
                    file.end_byte = (offset + bytes_to_process) as u64;
                } else {
                    file.end_byte = file.size as u64;
                }

                offset = file.end_byte as usize;
                files_to_process.push(file);
                size += bytes_to_process;
            }
        }

        files_threads.push(files_to_process);
    }

    files_threads
}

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
