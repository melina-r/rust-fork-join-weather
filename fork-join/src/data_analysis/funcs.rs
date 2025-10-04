use chrono::Datelike;
use chrono::NaiveDate;
use crate::data_analysis::data_structures::{ExtremeTemperature, Region, TemperatureRecord, WeatherData, WeatherRecord};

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

pub fn update_extreme_temps(record: &WeatherRecord, records: &mut WeatherData) {
    if let (Some(tmax), Some(tmin), Some(date)) = (record.tmax, record.tmin, Some(&record.date)) {
        let formated_data = match NaiveDate::parse_from_str(date, "%m/%d/%Y") {
            Ok(date) => date,
            Err(_) => return,
        };
        if let Some(station) = records.extreme_temps.get_mut(&record.id) {
            if tmax > station.max_temperature {
                station.max_temperature = tmax;
                station.date_max = formated_data;
            }
            if tmin < station.min_temperature {
                station.min_temperature = tmin;
                station.date_min = formated_data;
            }
        } else {
            records.extreme_temps.insert(record.id.clone(), ExtremeTemperature {
                date_max: formated_data,
                date_min: formated_data,
                max_temperature: tmax,
                min_temperature: tmin,
            });
        }
    } else {
        println!("Incomplete temperature data for record on date: {}", record.date);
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
        } else {
            // Si no hay precipitación, no se hace nada
            println!("No precipitation data for record on date: {}", record.date);
        }
    } else {
        println!("Failed to parse date: {}", record.date);
    }
}

pub fn update_avg_temps(record: &WeatherRecord, records: &mut WeatherData) {
    if record.tmax.is_none() || record.tmin.is_none() || record.date.is_empty() || record.latitude.is_nan() || record.longitude.is_nan() {
        println!("Incomplete data for record on date: {}", record.date);
        return;
    }

    let region = get_region(record.latitude, record.longitude);

    if let Some(date) = NaiveDate::parse_from_str(&record.date, "%m/%d/%Y").ok() {
        let year = date.year() as u16;
        let month = date.month() as u8;

        if let (Some(tmax), Some(tmin)) = (record.tmax, record.tmin) {
            let key = (region, year, month);
            let entry = records.monthly_avg_temps.entry(key).or_insert(TemperatureRecord {
                acc_tmax: 0.0,
                acc_tmin: 0.0,
                count: 0,
            });
            entry.acc_tmax += tmax;
            entry.acc_tmin += tmin;
            entry.count += 1;
        }
    }
}

pub fn proccess_record(record: &WeatherRecord) -> WeatherData {
    let mut records = WeatherData {
        extreme_temps: std::collections::HashMap::new(),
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
    for (station_id, extreme_temp) in &other.extreme_temps {
        if let Some(main_extreme) = main.extreme_temps.get_mut(station_id) {
            if extreme_temp.max_temperature > main_extreme.max_temperature {
                main_extreme.max_temperature = extreme_temp.max_temperature;
                main_extreme.date_max = extreme_temp.date_max;
            }
            if extreme_temp.min_temperature < main_extreme.min_temperature {
                main_extreme.min_temperature = extreme_temp.min_temperature;
                main_extreme.date_min = extreme_temp.date_min;
            }
        } else {
            main.extreme_temps.insert(station_id.clone(), ExtremeTemperature {
                date_max: extreme_temp.date_max,
                date_min: extreme_temp.date_min,
                max_temperature: extreme_temp.max_temperature,
                min_temperature: extreme_temp.min_temperature,
            });
        }
    }
}

pub fn merge_precipitation_records(main: &mut WeatherData, other: &WeatherData) {
    for ((region, year), prcp) in &other.precipitation_accum {
        let entry = main.precipitation_accum.entry((*region, *year)).or_insert(0.0);
        *entry += prcp;
    }
}

pub fn merge_avg_temps(main: &mut WeatherData, other: &WeatherData) {
    for ((region, year, month), temp_record) in &other.monthly_avg_temps {
        let entry = main.monthly_avg_temps.entry((*region, *year, *month)).or_insert(TemperatureRecord {
            acc_tmax: 0.0,
            acc_tmin: 0.0,
            count: 0,
        });
        entry.acc_tmax += temp_record.acc_tmax;
        entry.acc_tmin += temp_record.acc_tmin;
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