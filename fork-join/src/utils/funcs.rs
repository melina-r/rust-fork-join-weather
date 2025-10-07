use crate::data_analysis::data_structures::{WeatherData, WeatherRecord};
use std::fs;
use std::fs::OpenOptions;
use std::io::{BufWriter, Write};
use std::path::Path;

pub fn save_results(data: WeatherData, result_path: &str) {
    if !Path::new(result_path).exists() {
        fs::File::create(result_path).unwrap();
    }
    let mut file = OpenOptions::new()
        .write(true)
        .truncate(true)
        .open(result_path)
        .unwrap();

    //Guardar los resultados de temperaturas extremas
    // for temp in &data.extreme_temps.max_temperatures {
    //     let output = format!(
    //         "Max temperature: {} on date: {} in station: {}\n",
    //         temp.temperature, temp.date, temp.id
    //     );
    //     file.write_all(output.as_bytes()).unwrap();
    // }
    //
    // for temp in &data.extreme_temps.min_temperatures {
    //     let output = format!(
    //         "Min temperature: {} on date: {} in station: {}\n",
    //         temp.temperature, temp.date, temp.id
    //     );
    //     file.write_all(output.as_bytes()).unwrap();
    // }

    let mut max_precipitation = std::collections::HashMap::new();

    // Guardar los resultados de acumulado de precipitación anual por región
    for ((region, year), prcp) in &data.precipitation_accum {
        let entry = max_precipitation.entry(region).or_insert((year, prcp));
        if prcp > entry.1 {
            *entry = (year, prcp);
        }
    }
    for (region, (year, prcp)) in max_precipitation {
        let output = format!(
            "Max precipitation in region {:?} was {} in year {}\n",
            region, prcp, year
        );
        file.write_all(output.as_bytes()).unwrap();
    }

    // Guardar los resultados de temperatura promedio mensual

    for ((region, month), temp_record) in &data.monthly_avg_temps {
        let avg_tmax = temp_record.total_tmax / temp_record.count as f64;
        let avg_tmin = temp_record.total_tmin / temp_record.count as f64;
        let output = format!(
            "Average temp for region {:?} in month {}: Max: {}, Min: {}\n",
            region, month, avg_tmax, avg_tmin
        );
        file.write_all(output.as_bytes()).unwrap();
    }
}

pub fn csv_to_record(line: &str) -> Option<WeatherRecord> {
    let parts: Vec<&str> = line.split(',').collect();
    if parts.len() != 9 {
        return None;
    }

    // En la documentación se indica que las temperaturas, precipitaciones y evapotranspiración están escaladas a decimas de mm/°C por lo tanto divido por 10 para obtener un valor más útil
    fn parse_and_scale(value: &str, scale: f64) -> Option<f64> {
        value.parse::<f64>().ok().map(|v| v / scale)
    }

    Some(WeatherRecord {
        id: parts[0].to_string(),
        date: parts[1].to_string(),
        tmax: parse_and_scale(parts[2], 10.0),
        tmin: parse_and_scale(parts[3], 10.0),
        prcp: parse_and_scale(parts[5], 10.0),
        latitude: parts[6].parse::<f64>().ok()?,
        longitude: parts[7].parse::<f64>().ok()?,
    })
}

pub fn get_files_from_directory(dir_path: &str) -> Vec<String> {
    let data_dir = Path::new(dir_path);
    fs::read_dir(data_dir)
        .unwrap()
        .filter_map(|entry| {
            entry.ok().and_then(|e| {
                let path = e.path();
                if path.is_file() {
                    path.to_str().map(|s| s.to_string())
                } else {
                    None
                }
            })
        })
        .collect()
}

pub fn configure_rayon_threads(threads: usize) {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build_global()
        .unwrap();
}

pub fn append_benchmark_csv(threads: usize, duration_secs: f64, path: &str) {
    let file_exists = Path::new(path).exists();
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .unwrap();
    let mut writer = BufWriter::new(file);

    if !file_exists {
        writeln!(writer, "threads,duration_secs").unwrap();
    }
    writeln!(writer, "{},{}", threads, duration_secs).unwrap();
}
