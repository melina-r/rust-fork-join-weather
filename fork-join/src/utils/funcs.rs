use crate::data_analysis::data_structures::{WeatherData, WeatherRecord};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::fs;
use std::fs::OpenOptions;
use std::io::{BufWriter, Write};
use std::path::Path;

/// Guarda los resultados en un archivo JSON en el formato especificado.
///
/// # Parámetros
/// - `data`: Estructura que contiene los datos meteorológicos procesados.
/// - `result_path`: Ruta del archivo donde se guardarán los resultados.
pub fn save_results(data: WeatherData, result_path: &str) {
    let mut max_precipitation: HashMap<String, (u16, f64)> = HashMap::new();
    for ((region, year), prcp) in &data.precipitation_accum {
        let entry = max_precipitation
            .entry(region.to_string().clone())
            .or_insert((*year, *prcp));
        if prcp > &entry.1 {
            *entry = (*year, *prcp);
        }
    }
    let precipitation_accum: Value = json!(
        max_precipitation
            .iter()
            .map(|(region, (year, prcp))| {
                (region.clone(), json!({"year": year, "precipitation": prcp}))
            })
            .collect::<HashMap<_, _>>()
    );

    let mut monthly_avg_temps: HashMap<String, HashMap<String, Value>> = HashMap::new();
    for ((region, month), temp_record) in &data.monthly_avg_temps {
        let avg_tmax = temp_record.total_tmax / temp_record.count as f64;
        let avg_tmin = temp_record.total_tmin / temp_record.count as f64;
        monthly_avg_temps
            .entry(region.to_string().clone())
            .or_default()
            .insert(
                month.to_string(),
                json!({"avg_tmax": avg_tmax, "avg_tmin": avg_tmin}),
            );
    }
    let monthly_avg_temps_json: Value = json!(
        monthly_avg_temps
            .iter()
            .map(|(region, months)| { (region.clone(), months) })
            .collect::<HashMap<_, _>>()
    );

    let result_json = json!({
        "precipitation_accum": precipitation_accum,
        "monthly_avg_temps": monthly_avg_temps_json
    });

    if let Ok(json_str) = serde_json::to_string_pretty(&result_json) {
        if let Err(e) = fs::write(result_path, json_str) {
            eprintln!("Error al escribir el archivo JSON: {}", e);
        }
    } else {
        eprintln!("Error al serializar los resultados a JSON.");
    }
}

/// Convierte una línea CSV en un registro de datos meteorológicos (`WeatherRecord`).
/// Si la línea no tiene el formato esperado o no se puede parsear, devuelve `None`.     
pub fn csv_to_record(line: &str) -> Option<WeatherRecord> {
    let parts: Vec<&str> = line.split(',').collect();
    if parts.len() != 9 {
        return None;
    }
    // En la documentación se indica que las temperaturas, precipitaciones y evapotranspiración están
    // escaladas a decimas de mm/°C por lo tanto divido por 10 para obtener un valor más útil
    fn parse_and_scale(value: &str, scale: f64) -> Option<f64> {
        value.parse::<f64>().ok().map(|v| v / scale)
    }

    // ID,DATE,TMAX,TMIN,EVAP,PRCP,Latitude,Longitude,Elevation
    let record = WeatherRecord {
        date: parts[1].to_string(),
        tmax: parse_and_scale(parts[2], 10.0),
        tmin: parse_and_scale(parts[3], 10.0),
        prcp: parse_and_scale(parts[5], 10.0),
        latitude: if let Ok(val) = parts[6].parse::<f64>() {
            val
        } else {
            f64::NAN
        },
        longitude: if let Ok(val) = parts[7].parse::<f64>() {
            val
        } else {
            f64::NAN
        },
    };
    Some(record)
}

/// Obtiene una lista de rutas de archivos desde un directorio especificado.
/// Solo incluye archivos, no directorios.
pub fn get_files_from_directory(dir_path: &str) -> Vec<String> {
    let data_dir = Path::new(dir_path);
    if let Ok(entries) = fs::read_dir(data_dir) {
        entries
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
    } else {
        vec![]
    }
}

pub fn configure_rayon_threads(threads: usize) {
    if let Err(err) = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build_global()
    {
        eprintln!("Error al configurar el pool de hilos: {}", err);
    }
}

pub fn append_benchmark_csv(threads: usize, duration_secs: f64, path: &str) {
    let file_exists = Path::new(path).exists();
    let file = match OpenOptions::new().create(true).append(true).open(path) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Error al abrir el archivo: {}", e);
            return;
        }
    };
    let mut writer = BufWriter::new(file);

    if !file_exists && let Err(e) = writeln!(writer, "threads,duration_secs") {
        eprintln!("Error al escribir el encabezado CSV: {}", e);
    }

    if let Err(e) = writeln!(writer, "{},{}", threads, duration_secs) {
        eprintln!("Error al escribir los datos de benchmark: {}", e);
    }
}
