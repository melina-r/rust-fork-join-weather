use std::time::Instant;
use rayon::ThreadPoolBuilder;
use crate::data_analysis::funcs::format_results;
use crate::file_manager::funcs::process_files;

mod file_manager;
mod data_analysis;

fn main() {

    println!("Hello, world!");
    let start = Instant::now();

    const THREADS: usize = 12;

    ThreadPoolBuilder::new()
        .num_threads(THREADS)
        .build_global()
        .unwrap();

    let files = vec!["data/WeatherData(US).csv".to_string()];

    let result = process_files(files);
    format_results(result);

    let duration = start.elapsed();

    println!("El código tardó: {:?}", duration);
}
