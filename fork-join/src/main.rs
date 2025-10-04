use std::time::Instant;
use rayon::ThreadPoolBuilder;
use crate::file_manager::funcs::process_files;

mod file_manager;
mod data_analysis;

fn main() {

    println!("Hello, world!");
    let start = Instant::now();

    const THREADS: usize = 16;

    ThreadPoolBuilder::new()
        .num_threads(THREADS)
        .build_global()
        .unwrap();

    let files = vec!["data/meteonet_smaller.csv".to_string()];

    let result = process_files(files);
    println!("Total lines read: {:#?}", result);

    let duration = start.elapsed();

    println!("El código tardó: {:?}", duration);
}
