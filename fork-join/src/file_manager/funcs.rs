use std::fs::File;
use csv::{Reader, StringRecord};

pub fn read_files_to_lines(paths: Vec<String>) -> Vec<StringRecord> {
    let mut lines: Vec<StringRecord> = Vec::new();
    for path in paths {
        if let Ok(file) = File::open(path) {
            let reader = Reader::from_reader(file);
            for record in reader.into_records() {
                if let Ok(record) = record {
                    lines.push(record);
                }
            }
        }
    }

    lines
}
