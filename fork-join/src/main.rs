use rayon::iter::ParallelIterator;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::thread;
use std::time::Instant;
use rayon::prelude::{IntoParallelRefIterator, ParallelBridge};
use rayon::ThreadPoolBuilder;
use crate::data_analysis::data_structures::WeatherData;
use crate::data_analysis::funcs::{csv_to_record, merge_records, proccess_record};
//use crate::file_manager::funcs::{preprocess_files, process_files};

mod file_manager;
mod data_analysis;

fn read_lines(files: Vec<&str>, chunk_size: u64, i: u64) {
    println!("Reading files...");
}

fn main() {

    println!("Hello, world!");
    let start = Instant::now();

    const THREADS: usize = 1;
    const MAX_SIZE_LINE: usize = 1024;

    ThreadPoolBuilder::new()
        .num_threads(THREADS)
        .build_global()
        .unwrap();

    let files = vec!["data/meteonet_smaller.csv"];

    let (sender, receiver) = crossbeam::channel::unbounded();

    thread::spawn({
        move || {
            for path in files {
                println!("Processing file: {}", path);
                let file = File::open(path).unwrap();
                let reader = BufReader::new(file);
                for line in reader.lines() {
                    let line = line.unwrap();
                    // Enviamos la línea a procesar
                    if sender.send(line).is_err() {
                        break; // canal cerrado -> terminamos
                    }
                }
            }
        }
    });

    let result = receiver
        .into_iter()
        .par_bridge().map(
            |line| {
                println!("Processing line: {} in thread {:?}", &line, thread::current().id());
                let record = csv_to_record(&line);
                if let Some(_rec) = record {
                    proccess_record(&_rec)
                } else {
                    println!("Failed to parse line: {}", &line);
                    WeatherData {
                        extreme_temps: HashMap::new(),
                        precipitation_accum: HashMap::new(),
                        monthly_avg_temps: HashMap::new(),
                    }
                }
            }
        ).reduce(
        || WeatherData {
            extreme_temps: HashMap::new(),
            precipitation_accum: HashMap::new(),
            monthly_avg_temps: HashMap::new(),
        },
        |mut acc, data| {
            println!("Merging partial results: {:#?} with {:#?}", acc, data);
            // Aquí se combinarían los resultados parciales en `acc`
            // Combinar extreme_temps
            merge_records(&mut acc, &data);

            println!("Merged results: {:#?}", acc);
            acc
        }
    );


    //let files_info = preprocess_files(files, THREADS);
    //let resume = process_files(files_info);

    println!("Total lines read: {:#?}", result);

    let duration = start.elapsed();

    println!("El código tardó: {:?}", duration);
}
