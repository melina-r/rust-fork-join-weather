use rayon::iter::ParallelIterator;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::thread;
use rayon::prelude::{ParallelBridge};
use crate::data_analysis::data_structures::WeatherData;
use crate::data_analysis::funcs::{csv_to_record, merge_records, proccess_record};

pub fn process_files(files: Vec<String>) -> WeatherData {

    let (sender, receiver) = crossbeam::channel::unbounded();

    thread::spawn({
        move || {
            for path in files {
                println!("Processing file: {}", path);
                let file = File::open(path).unwrap();
                let reader = BufReader::new(file);
                for line in reader.lines() {
                    let line = line.unwrap();

                    if sender.send(line).is_err() {
                        break;
                    }
                }
            }
        }
    });

    process_lines(receiver)
}

fn process_line(line: String) -> WeatherData {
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

fn process_lines(lines: crossbeam::channel::Receiver<String>) -> WeatherData {
    lines
        .into_iter()
        .par_bridge().map(
        |line| {
            process_line(line)
        }
    ).reduce(
        || WeatherData {
            extreme_temps: HashMap::new(),
            precipitation_accum: HashMap::new(),
            monthly_avg_temps: HashMap::new(),
        },
        |mut acc, data| {
            println!("Merging partial results: {:#?} with {:#?}", acc, data);
            merge_records(&mut acc, &data);

            println!("Merged results: {:#?}", acc);
            acc
        }
    )
}