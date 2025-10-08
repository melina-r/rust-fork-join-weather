use crate::data_analysis::analysis::{merge_records, proccess_record};
use crate::data_analysis::data_structures::WeatherData;
use crate::utils::funcs::csv_to_record;
use rayon::iter::ParallelIterator;
use rayon::prelude::ParallelBridge;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::thread;

/// Procesa una lista de archivos CSV y devuelve los datos meteorológicos agregados.
///
/// Crea un hilo productor que lee las líneas de los archivos y las envía a través de un canal.
/// El hilo principal consume las líneas del canal, las procesa en paralelo y agrega los resultados
/// a una estructura `WeatherData`.
pub fn process_files(files: Vec<String>) -> WeatherData {
    let (sender, receiver) = crossbeam::channel::unbounded();

    thread::spawn({
        move || {
            for path in files {
                let file = match File::open(&path) {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("Error al abrir el archivo {}: {}", path, e);
                        continue;
                    }
                };
                let reader = BufReader::new(file);
                for line in reader.lines() {
                    let line = match line {
                        Ok(l) => l,
                        Err(e) => {
                            eprintln!("Error al leer una línea del archivo {}: {}", path, e);
                            continue;
                        }
                    };

                    if sender.send(line).is_err() {
                        break;
                    }
                }
            }
        }
    });

    process_lines(receiver)
}

/// Procesa una línea csv para convertirla en un registro de datos meteorológicos
/// y luego procesa ese registro para obtener los datos agregados.
/// Si la línea no se puede convertir en un registro válido, devuelve una estructura vacía.
fn process_line(line: String) -> WeatherData {
    let record = csv_to_record(&line);
    if let Some(rec) = record {
        proccess_record(&rec)
    } else {
        WeatherData {
            precipitation_accum: HashMap::new(),
            monthly_avg_temps: HashMap::new(),
        }
    }
}

/// Procesa las líneas recibidas a través del canal en paralelo,
/// aplicando `process_line` a cada línea y luego combinando los resultados
/// en una única estructura `WeatherData`.
fn process_lines(lines: crossbeam::channel::Receiver<String>) -> WeatherData {
    lines.into_iter().par_bridge().map(process_line).reduce(
        || WeatherData {
            precipitation_accum: HashMap::new(),
            monthly_avg_temps: HashMap::new(),
        },
        |mut acc, data| {
            merge_records(&mut acc, &data);
            acc
        },
    )
}
