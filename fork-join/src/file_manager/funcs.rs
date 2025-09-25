use crate::file_manager::FileParameters;
use std::fs::File;
use std::collections::HashMap;
use std::io::{BufRead, Seek};

/// Representa los diferentes tipos de valores que pueden aparecer en los datos CSV.
#[derive(Debug, Clone)]
pub enum CsvValue {
    Text(String),
    Integer(i32),
    Float(f64),
}

impl CsvValue {
    pub fn to_string(&self) -> String {
        match self {
            CsvValue::Text(s) => s.clone(),
            CsvValue::Integer(i) => i.to_string(),
            CsvValue::Float(f) => f.to_string(),
        }
    }
}

/// Crea un struct FileParameters para cada archivo del vector recibido.
///
/// # Argumentos
///
/// * `files` - Un vector de referencias a rutas de archivos.
///
/// # Retorna
///
/// Un vector de `FileParameters` que contiene la información de cada archivo.
/// Si un archivo no puede abrirse o no se puede obtener su metadata, se omite.
///
/// # Ejemplo
///
/// ```
/// let archivos = vec!["archivo1.txt", "archivo2.txt"];
/// let info = get_files_info(archivos);
/// ```
fn get_files_info(files: Vec<&str>) -> Vec<FileParameters> {
    let mut files_info: Vec<FileParameters> = Vec::with_capacity(files.len());

    for file in files {
        if let Ok(f) = File::open(file) {
            let size = if let Ok(metadata) = f.metadata() {
                metadata.len() as usize
            } else {
                continue;
            };
            println!("File: {} - Size: {}", file, size);
            let file_info = FileParameters {
                path: file.to_string(),
                size,
                start_byte: 0,
                end_byte: 0,
            };
            files_info.push(file_info);
        }
    }

    files_info
}

/// Calcula el tamaño del chunk para cada hilo basado en el tamaño total de los archivos y la cantidad de hilos.
///
/// # Argumentos
/// * `files_info` - Un vector de `FileParameters` que contiene la información de los archivos.
/// * `cant_threads` - La cantidad de hilos a utilizar.
///
/// # Retorna
/// El tamaño del chunk que cada hilo debe procesar.
/// # Ejemplo
/// ```
/// let files_info = vec![FileParameters{path: "archivo1.txt".to_string(), size: 1000, start_byte: 0, end_byte: 0}];
/// let chunk_size = get_chunk_size(&files_info, 4);
/// assert_eq!(chunk_size, 250);
/// ```
fn get_chunk_size(files_info: &Vec<FileParameters>, cant_threads: usize) -> usize {
    let mut total_size = 0;
    files_info.iter().for_each(|x| total_size += x.size);
    let chunk_size = total_size / cant_threads;
    println!("Total size: {} - Chunk size {}", total_size, chunk_size);
    chunk_size
}

/// Preprocesa los archivos para distribuir su lectura entre varios hilos.
/// # Argumentos
/// * `files` - Un vector de referencias a rutas de archivos.
/// * `cant_threads` - La cantidad de hilos a utilizar.
/// # Retorna
/// Un vector de vectores, donde cada subvector contiene los `FileParameters` que un hilo debe procesar.
/// # Ejemplo
/// ```
/// let archivos = vec!["archivo1.txt", "archivo2.txt"];
/// let files_info = preprocess_files(archivos, 4);
/// ```
pub fn preprocess_files(files: Vec<&str>, cant_threads: usize) -> Vec<Vec<FileParameters>> {
    let files_info = get_files_info(files);
    let chunk_size = get_chunk_size(&files_info, cant_threads);

    let mut files_threads = Vec::with_capacity(cant_threads);
    let mut current_file_index = 0;
    let mut offset = 0;

    for i in 0..cant_threads {
        let mut size = 0;
        let mut files_to_process = Vec::new();

        while size < chunk_size && current_file_index < files_info.len() {
            let info = &files_info[current_file_index];
            let current_file_size = info.size - offset;
            let mut file = FileParameters {
                path: info.path.clone(),
                size: info.size,
                start_byte: offset as u64,
                end_byte: 0,
            };

            if current_file_size + size <= chunk_size {
                file.end_byte = file.size as u64;
                files_to_process.push(file);
                size += current_file_size;
                current_file_index += 1;
                offset = 0;
            } else {
                let bytes_to_process = chunk_size - size;
                file.end_byte = if i < cant_threads - 1 {
                    (offset + bytes_to_process) as u64
                } else {
                    file.size as u64
                };
                offset += bytes_to_process;
                files_to_process.push(file);
                size += bytes_to_process;
                if offset >= info.size {
                    current_file_index += 1;
                    offset = 0;
                }
            }
        }

        files_threads.push(files_to_process);
    }

    files_threads
}

/// Procesa una línea de datos CSV y extrae los campos relevantes en un HashMap con tipos apropiados.
///
/// Esta función toma una línea de texto en formato CSV y la divide en columnas,
/// extrayendo información específica sobre estaciones meteorológicas como ubicación,
/// fecha, dirección del viento, velocidad del viento, precipitación y temperatura.
/// Los valores se convierten a sus tipos apropiados (enteros, flotantes o texto).
///
/// # Formato de línea CSV
/// 
/// La línea CSV debe tener el siguiente formato con 12 columnas separadas por comas:
/// 0. `number_sta` - número de estación (texto)
/// 1. `lat` - latitud de la estación (float)
/// 2. `lon` - longitud de la estación (float)
/// 3. `height_sta` - altura de la estación (float)
/// 4. `date` - fecha en formato "YYYY-MM-DD HH:mm:ss" (texto)
/// 5. `dd` - dirección del viento en grados (float)
/// 6. `ff` - velocidad del viento [m/s] (float)
/// 7. `precip` - precipitación [kg/m²] (float)
/// 8. `hu` - humedad [%] (float)
/// 9. `td` - temperatura del punto de rocío [K] (float)
/// 10. `t` - temperatura [K] (float)
/// 11. `psl` - presión a nivel del mar [Pa] (float)
///
/// # Argumentos
///
/// * `line` - Una referencia a string que contiene una línea de datos CSV.
///
/// # Retorna
///
/// Un `HashMap<&str, CsvValue>` que contiene los siguientes campos extraídos con sus tipos apropiados:
/// - `"station"` - Número de estación (texto)
/// - `"lat"` - Latitud de la estación (float)
/// - `"lon"` - Longitud de la estación (float)
/// - `"date"` - Fecha de la medición (texto)
/// - `"wind_direction"` - Dirección del viento en grados (float)
/// - `"wind_speed"` - Velocidad del viento en m/s (float)
/// - `"precipitation"` - Precipitación en kg/m² (float)
/// - `"temperature"` - Temperatura en K (float)
///
/// # Ejemplo
///
/// ```
/// let line = "STATION1,40.7128,-74.0060,10,2023-01-01 12:00:00,180,15.5,0.0,65,273.15,298.15,101325";
/// let data = process_line(line);
/// if let Some(CsvValue::Text(station)) = data.get("station") {
///     assert_eq!(station, "STATION1");
/// }
/// if let Some(CsvValue::Float(temp)) = data.get("temperature") {
///     assert_eq!(*temp, 298.15);
/// }
/// ```
///
/// # Errores
///
/// Si algún valor no puede ser parseado al tipo esperado, se utilizará un valor por defecto:
/// - Para flotantes: `0.0`
/// - Para enteros: `0`
/// - Para texto: `""` (cadena vacía)
///
/// Si la línea no contiene suficientes columnas, se retornará un `HashMap` vacío.
pub fn process_line(line: &str) -> HashMap<&str, CsvValue> {
    let columns: Vec<&str> = line.split(',').collect();
    if columns.len() < 11 {
        return HashMap::new();
    }

    let mut result = HashMap::new();
    
    let parse_float = |s: &str| -> f64 {
        s.trim().parse::<f64>().unwrap_or(0.0)
    };
    
    result.insert("station", CsvValue::Text(columns[0].to_string()));
    result.insert("lat", CsvValue::Float(parse_float(columns[1])));
    result.insert("lon", CsvValue::Float(parse_float(columns[2])));
    result.insert("date", CsvValue::Text(columns[4].to_string()));
    result.insert("wind_direction", CsvValue::Float(parse_float(columns[5])));
    result.insert("wind_speed", CsvValue::Float(parse_float(columns[6])));
    result.insert("precipitation", CsvValue::Float(parse_float(columns[7])));
    result.insert("temperature", CsvValue::Float(parse_float(columns[10])));
    
    result
}

pub fn process_files(files: &Vec<FileParameters>) {
    let mut precip_total = 0.0;
    for file_info in files {
        println!("Processing file: {}", file_info.path);

        let file = File::open(&file_info.path).expect("Unable to open file");
        let mut reader = std::io::BufReader::new(file);
        reader.seek(std::io::SeekFrom::Start(file_info.start_byte)).expect("Unable to seek");

        let mut buffer = String::new();
        let mut current_pos = file_info.start_byte;
        while current_pos < file_info.end_byte {
            buffer.clear();
            let bytes_read = reader.read_line(&mut buffer).expect("Unable to read line");
            if bytes_read == 0 {
                break; // EOF
            }
            current_pos += bytes_read as u64;
            let data = process_line(buffer.trim());
            if data.is_empty() {
                continue;
            }
            if let Some(CsvValue::Float(precip)) = data.get("precipitation") {
                precip_total += precip;
            }
            println!("{:?}", data);

            /*
            Acá debería ir la lógica para procesar los datos extraídos.
            agregar la temperatura a un acymulador por mes y estación
            chequear si la velocidad del viento es mayor a la máxima registrada para esta estación
            registrar la precipitación para la región correspondiente

            */

        }
    }
    println!("Total precipitation: {}", precip_total);
}