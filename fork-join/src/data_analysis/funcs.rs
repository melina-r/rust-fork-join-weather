use chrono::Datelike;
use chrono::NaiveDate;
use crate::data_analysis::data_structures::{ExtremeTemperature, ExtremeTemperatureEntry, Region, TemperatureRecord, WeatherData, WeatherRecord};

/*
Transformaciones a realizar:
1. Fechas de las temperaturas extremas máxima y mínima para una estación
Quedarnos con las 3 estaciones con las mayores temperaturas máximas y las 3 estaciones con las menores temperaturas mínimas.

2. Acumulado de precipitación anual por región
Quedarnos con el año con mayor precipitación acumulada por región.

3. Temperatura promedio mensual por región, mes y año
Calcular la temperatura promedio mensual por región, mes y año.

Formato del resultado:
{
    "extreme_temps": {
        max_temps: [
            {"station_id": "USW00094728", "date": "2019-07-20", "max_temperature": 45.0},
            {"station_id": "USW00023174", "date": "2019-07-24", "max_temperature": 44.0},
            {"station_id": "USW00023174", "date": "2019-07-23", "max_temperature": 43.0}
        ],
        min_temps: [
            {"station_id": "USW00094728", "date": "2019-01-30", "min_temperature": -20.0},
            {"station_id": "USW00023174", "date": "2019-01-31", "min_temperature": -19.0},
            {"station_id": "USW00023174", "date": "2019-01-29", "min_temperature": -18.0}
        ]   
    },
    "precipitation_accum": {
        "Northwest": {"year": 2019, "precipitation": 2000.0},
        "Southwest": {"year": 2019, "precipitation": 1500.0},
        "Northeast": {"year": 2019, "precipitation": 1800.0},
        "Southeast": {"year": 2019, "precipitation": 1700.0}
    },
    "monthly_avg_temps": {
        "Northwest": {
            "1": {"avg_tmax": 10.0, "avg_tmin": 0.0},
            "2": {"avg_tmax": 12.0, "avg_tmin": 2.0},
            ...
            "12": {"avg_tmax": 8.0, "avg_tmin": -2.0}       
        },
        ...
     }
}

*/

const TOP_N_EXTREMES_DAYS: usize = 3;

pub fn csv_to_record(line: &str) -> Option<WeatherRecord> {
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(line.as_bytes());
    let record = rdr.deserialize().next();
    match record {
        Some(Ok(rec)) => Some(rec),
        _ => None,
    }
}

fn add_element_to_vec<T: PartialOrd + Clone>(vec: &mut Vec<T>, element: T, max_size: usize, descending: bool) {
    /*
Considerando que siempre nos quedamos con solo 3 registros y lo ordenamos cada vez que añadimos uno nuevo, como mucho vamos a tener 4 elementos en cada vector. Por lo tanto, la complejidad de ordenar y recortar el vector no es significativa en este caso.
*/
    vec.push(element);
    if descending {
        vec.sort_by(|a, b| b.partial_cmp(a).unwrap());
    } else {
        vec.sort_by(|a, b| a.partial_cmp(b).unwrap());
    }
    vec.truncate(max_size);
}

pub fn update_extreme_temps(record: &WeatherRecord, records: &mut WeatherData) {
    if let (Some(tmax), Some(tmin), Some(date)) = (record.tmax, record.tmin, Some(&record.date)) {
        let formated_data = match NaiveDate::parse_from_str(date, "%m/%d/%Y") {
            Ok(date) => date,
            Err(_) => return,
        };
        
        let max_entry = ExtremeTemperatureEntry{
            date: formated_data,
            temperature: tmax,
            id: record.id.clone(),
        };
        let min_entry = ExtremeTemperatureEntry{
            date: formated_data,
            temperature: tmin,
            id: record.id.clone(),
        };


        add_element_to_vec(records.extreme_temps.min_temperatures.as_mut(), min_entry, TOP_N_EXTREMES_DAYS, false);
        add_element_to_vec(records.extreme_temps.max_temperatures.as_mut(), max_entry, TOP_N_EXTREMES_DAYS, true);
    } 
}


pub fn get_region(latitude: f64, longitude: f64) -> Region {
    if latitude >= 40.0 && longitude < -100.0 {
        Region::Northwest
    } else if latitude < 40.0 && longitude < -100.0 {
        Region::Southwest
    } else if latitude >= 40.0 && longitude >= -100.0 {
        Region::Northeast
    } else {
        Region::Southeast
    }
}

pub fn update_precipitation(record: &WeatherRecord, records: &mut WeatherData) {
    if record.prcp.is_none() || record.date.is_empty() || record.latitude.is_nan() || record.longitude.is_nan() {
        return;
    }

    let region = get_region(record.latitude, record.longitude);

    if let Some(date) = NaiveDate::parse_from_str(&record.date, "%m/%d/%Y").ok() {
        let year = date.year() as u16;

        if let Some(prcp) = record.prcp {
            let key = (region, year);
            let entry = records.precipitation_accum.entry(key).or_insert(0.0);
            *entry += prcp;
        }
    } 
}

pub fn update_avg_temps(record: &WeatherRecord, records: &mut WeatherData) {
    if record.tmax.is_none() || record.tmin.is_none() || record.date.is_empty() || record.latitude.is_nan() || record.longitude.is_nan() {
        return;
    }

    let region = get_region(record.latitude, record.longitude);

    if let Some(date) = NaiveDate::parse_from_str(&record.date, "%m/%d/%Y").ok() {
        let month = date.month() as u8;

        if let (Some(tmax), Some(tmin)) = (record.tmax, record.tmin) {
            let key = (region, month);
            let entry = records.monthly_avg_temps.entry(key).or_insert(TemperatureRecord {
                total_tmax: 0.0,
                total_tmin: 0.0,
                count: 0,
            });
            entry.total_tmax += tmax;
            entry.total_tmin += tmin;
            entry.count += 1;
        }
    }
}

pub fn proccess_record(record: &WeatherRecord) -> WeatherData {
    let mut records = WeatherData {
        extreme_temps: ExtremeTemperature {
            max_temperatures: Vec::new(),
            min_temperatures: Vec::new(),
        },
        precipitation_accum: std::collections::HashMap::new(),
        monthly_avg_temps: std::collections::HashMap::new(),
    };
    // Temperaturas extremas
    update_extreme_temps(record, &mut records);

    // Acumulado de precipitación anual por región
    update_precipitation(record, &mut records);

    // Temperatura promedio mensual por región, mes y año
    update_avg_temps(record, &mut records);

    records
}

pub fn merge_extreme_temps(main: &mut WeatherData, other: &WeatherData) {
    for entry in &other.extreme_temps.max_temperatures {
        add_element_to_vec(main.extreme_temps.max_temperatures.as_mut(), entry.clone(), TOP_N_EXTREMES_DAYS, true);
    }
    for entry in &other.extreme_temps.min_temperatures {
        add_element_to_vec(main.extreme_temps.min_temperatures.as_mut(), entry.clone(), TOP_N_EXTREMES_DAYS, false);
    }
}

pub fn merge_precipitation_records(main: &mut WeatherData, other: &WeatherData) {
    for ((region, year), prcp) in &other.precipitation_accum {
        let entry = main.precipitation_accum.entry((*region, *year)).or_insert(0.0);
        *entry += prcp;
    }
}

pub fn merge_avg_temps(main: &mut WeatherData, other: &WeatherData) {
    for ((region, month), temp_record) in &other.monthly_avg_temps {
        let entry = main.monthly_avg_temps.entry((*region, *month)).or_insert(TemperatureRecord {
            total_tmax: 0.0,
            total_tmin: 0.0,
            count: 0,
        });
        entry.total_tmax += temp_record.total_tmax;
        entry.total_tmin += temp_record.total_tmin;
        entry.count += temp_record.count;
    }
}


pub fn merge_records(main: &mut WeatherData, other: &WeatherData) {
    // Para las temperaturas extremas todas las estaciones con mismo id se comparan y se queda con la mayor y menor temperatura
    merge_extreme_temps(main, other);

    // Para el acumulado de precipitación anual por región se suman los valores de las regiones y años iguales
    merge_precipitation_records(main, other);

    // Para la temperatura promedio mensual por región, mes y año se suman los acumulados y contadores de las regiones, años y meses iguales
    merge_avg_temps(main, other);
}

pub fn format_results(mut data: WeatherData) {
    // Mostrar los resultados de temperaturas extremas
    for temp in &data.extreme_temps.max_temperatures {
        println!("Max temperature: {} on date: {} in station: {}", temp.temperature, temp.date, temp.id);
    }

    for temp in &data.extreme_temps.min_temperatures {
        println!("Min temperature: {} on date: {} in station: {}", temp.temperature, temp.date, temp.id);
    }
    
    let mut max_precipitation = std::collections::HashMap::new();
    
    // Formatear los resultados de acumulado de precipitación anual por región
    for ((region, year), prcp) in &data.precipitation_accum {
        let entry = max_precipitation.entry(region).or_insert((year, prcp));
        if prcp > entry.1 {
            *entry = (year, prcp);
        }
    }
    for (region, (year, prcp)) in max_precipitation {
        println!("Max precipitation in region {:?} was {} in year {}", region, prcp, year);
    }
    
    // Formatear los resultados de temperatura promedio mensual
    
    for ((region, month), temp_record) in &data.monthly_avg_temps {
        let avg_tmax = temp_record.total_tmax / temp_record.count as f64;
        let avg_tmin = temp_record.total_tmin / temp_record.count as f64;
        println!("Average temp for region {:?} in month {}: Max: {}, Min: {}", region, month, avg_tmax, avg_tmin);
    }
}