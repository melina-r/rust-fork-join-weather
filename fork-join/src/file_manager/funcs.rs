use crate::data_analysis::data_structures::{ExtremeTemperature, WeatherData};
use crate::data_analysis::funcs::{merge_records, proccess_record};
use crate::utils::funcs::csv_to_record;
use rayon::iter::ParallelIterator;
use rayon::prelude::ParallelBridge;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::thread;

pub fn process_files(files: Vec<String>) -> WeatherData {
    let (sender, receiver) = crossbeam::channel::unbounded();

    thread::spawn({
        move || {
            for path in files {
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
    let record = csv_to_record(&line);
    if let Some(_rec) = record {
        proccess_record(&_rec)
    } else {
        WeatherData {
            // extreme_temps: ExtremeTemperature {
            //     max_temperatures: Vec::new(),
            //     min_temperatures: Vec::new(),
            // },
            precipitation_accum: HashMap::new(),
            monthly_avg_temps: HashMap::new(),
        }
    }
}

fn process_lines(lines: crossbeam::channel::Receiver<String>) -> WeatherData {
    lines.into_iter().par_bridge().map(process_line).reduce(
        || WeatherData {
            // extreme_temps: ExtremeTemperature {
            //     max_temperatures: Vec::new(),
            //     min_temperatures: Vec::new(),
            // },
            precipitation_accum: HashMap::new(),
            monthly_avg_temps: HashMap::new(),
        },
        |mut acc, data| {
            merge_records(&mut acc, &data);
            acc
        },
    )
}
