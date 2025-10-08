use crate::file_manager::files::process_files;
use crate::utils::funcs::{
    append_benchmark_csv, configure_rayon_threads, get_files_from_directory, save_results,
};
use std::env;
use std::time::Instant;

mod data_analysis;
mod file_manager;
mod utils;

fn main() {
    let args: Vec<String> = env::args().collect();
    // Número de threads a utilizar. Por defecto, 4.
    let threads: usize = if args.len() >= 2 && args[1] == "--threads" {
        args[2].parse().unwrap_or(4)
    } else {
        4
    };
    configure_rayon_threads(threads);

    let files = get_files_from_directory("data/");

    let start = Instant::now();
    let result = process_files(files);
    let duration = start.elapsed();

    save_results(result, "results.json");
    append_benchmark_csv(threads, duration.as_secs_f64(), "benchmark.csv");
    println!("El código tardó: {:?}", duration);
}
