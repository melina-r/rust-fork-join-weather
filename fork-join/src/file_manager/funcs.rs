use std::collections::HashMap;
use rayon::iter::ParallelIterator;
use crate::file_manager::FileParameters;
use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use rayon::prelude::{IntoParallelRefIterator, ParallelBridge};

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


pub fn process_files(files_params: Vec<Vec<FileParameters>>) -> usize {
    files_params.par_iter().flat_map(
        |file_params| {
            let mut lines = Vec::new();
            for file_param in file_params {
                println!("Processing file: {} - from {} to {}", file_param.path, file_param.start_byte, file_param.end_byte);
                let mut file = File::open((file_param.path).as_str()).unwrap();
                file.seek(SeekFrom::Start(file_param.start_byte)).unwrap();
                let mut reader = BufReader::new(file);
                while (reader.stream_position().unwrap() < file_param.end_byte) {
                    let mut line = String::new();
                    let bytes_read = reader.read_line(&mut line).unwrap();
                    if bytes_read == 0 {
                        break; // EOF reached
                    }
                    lines.push(line);
                }
            }
            lines
        }
    ).map(
        |line| {
            // Aquí puedes procesar cada línea como desees
            1
        }
    ).reduce(
        || 0,
        |a, b| a + b
    )
}