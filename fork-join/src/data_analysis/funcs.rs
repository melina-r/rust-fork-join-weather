use crate::data_analysis::data_structures::{
    Region, TemperatureRecord, WeatherData, WeatherRecord,
};

#[inline(always)]
fn parse_date(date: &str) -> Option<(u16, u8)> {
    // Busca las posiciones de las barras
    let parts: Vec<&str> = date.split('/').collect();
    if parts.len() != 3 {
        return None;
    }
    let month = parts[0].parse::<u8>().ok()?;
    let year = parts[2].parse::<u16>().ok()?;
    Some((year, month))
}

fn get_region(lat: f64, lon: f64) -> Region {
    if lon < -100.0 {
        if lat >= 40.0 {
            Region::Northwest
        } else {
            Region::Southwest
        }
    } else if lat >= 40.0 {
        Region::Northeast
    } else {
        Region::Southeast
    }
}

pub fn update_precipitation(record: &WeatherRecord, records: &mut WeatherData) {
    let region = get_region(record.latitude, record.longitude);

    if let Some((year, _)) = parse_date(record.date.as_str())
        && let Some(prcp) = record.prcp
    {
        let key = (region, year);
        let entry = records.precipitation_accum.entry(key).or_insert(0.0);
        *entry += prcp;
    }
}

pub fn update_avg_temps(record: &WeatherRecord, records: &mut WeatherData) {
    let region = get_region(record.latitude, record.longitude);

    if let Some((_, month)) = parse_date(record.date.as_str())
        && let (Some(tmax), Some(tmin)) = (record.tmax, record.tmin)
    {
        let key = (region, month);
        let entry = records
            .monthly_avg_temps
            .entry(key)
            .or_insert(TemperatureRecord {
                total_tmax: 0.0,
                total_tmin: 0.0,
                count: 0,
            });
        entry.total_tmax += tmax;
        entry.total_tmin += tmin;
        entry.count += 1;
    }
}

pub fn proccess_record(record: &WeatherRecord) -> WeatherData {
    if record.date.is_empty()
        || record.latitude.is_nan()
        || record.longitude.is_nan()
        || (record.tmax.is_none() && record.tmin.is_none() && record.prcp.is_none())
    {
        return WeatherData {
            precipitation_accum: std::collections::HashMap::new(),
            monthly_avg_temps: std::collections::HashMap::new(),
        };
    }

    let mut records = WeatherData {
        precipitation_accum: std::collections::HashMap::new(),
        monthly_avg_temps: std::collections::HashMap::new(),
    };

    // Acumulado de precipitación anual por región
    update_precipitation(record, &mut records);

    // Temperatura promedio mensual por región, mes y año
    update_avg_temps(record, &mut records);
    records
}

pub fn merge_precipitation_records(main: &mut WeatherData, other: &WeatherData) {
    for ((region, year), prcp) in &other.precipitation_accum {
        let entry = main
            .precipitation_accum
            .entry((*region, *year))
            .or_insert(0.0);
        *entry += prcp;
    }
}

pub fn merge_avg_temps(main: &mut WeatherData, other: &WeatherData) {
    for ((region, month), temp_record) in &other.monthly_avg_temps {
        let entry = main
            .monthly_avg_temps
            .entry((*region, *month))
            .or_insert(TemperatureRecord {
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
    // Para el acumulado de precipitación anual por región se suman los valores de las regiones y años iguales
    merge_precipitation_records(main, other);

    // Para la temperatura promedio mensual por región, mes y año se suman los acumulados y contadores de las regiones, años y meses iguales
    merge_avg_temps(main, other);
}
