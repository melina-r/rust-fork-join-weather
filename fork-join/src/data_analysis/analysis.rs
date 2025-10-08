use crate::data_analysis::data_structures::{
    Region, TemperatureRecord, WeatherData, WeatherRecord,
};

/// Parsea la fecha en formato "MM/DD/YYYY" y devuelve `Some((Año, Mes))`
/// Si el formato es incorrecto, devuelve `None`
///
/// # Ejemplos
/// ```
/// let date = "12/31/2020";
/// let result = parse_date(date);
/// assert_eq!(result, Some((2020, 12)));
/// let invalid_date = "31/12/2020";
/// let result = parse_date(invalid_date);
/// assert_eq!(result, None);
/// ```
#[inline(always)]
fn parse_date(date: &str) -> Option<(u16, u8)> {
    let parts: Vec<&str> = date.split('/').collect();
    if parts.len() != 3 {
        return None;
    }
    let month = parts[0].parse::<u8>().ok()?;
    let year = parts[2].parse::<u16>().ok()?;
    Some((year, month))
}

/// Determina la región geográfica basada en latitud y longitud.
/// - Northwest: lat >= 40 and lon < -100
/// - Southwest: lat < 40 and lon < -100
/// - Northeast: lat >= 40 and lon >= -100
/// - Southeast: lat < 40 and lon >= -100
///
/// # Ejemplos
/// ```
/// let region = get_region(45.0, -120.0);
/// assert_eq!(region, Region::Northwest);
/// ```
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

/// Actualiza el acumulado de precipitación anual por región en `records`.
/// Si el registro no tiene fecha o precipitación, no hace nada.
///
/// # Parametros
/// - `record`: Registro de datos meteorológicos de una observación del dataset.
/// - `records`: Estructura donde se almacenan los resultados acumulados de todas las observaciones.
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

/// Guarda las temperaturas registradas en `record` dentro del conjunto que le corresponda según
/// region y mes dentro de `records`.
/// Si el registro no tiene fecha, tmax o tmin, no hace nada.
///
/// # Parametros
/// - `record`: Registro de datos meteorológicos de una observación del dataset.
/// - `records`: Estructura donde se almacenan los resultados acumulados de todas las observaciones.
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

/// Procesa un registro de datos meteorológicos y actualiza las estructuras de datos
/// correspondientes a acumulado de precipitación anual por región y temperatura promedio mensual
/// por región, mes y año.
/// Si el registro no tiene fecha, latitud, longitud o no tiene datos de tmax, tmin o prcp,
/// devuelve estructuras vacías.
///
/// # Parametros
/// - `record`: Registro de datos meteorológicos de una observación del dataset.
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

/// Combina los datos de precipitación de `other` en `main`, sumando los valores
/// de las regiones y años iguales.
pub fn merge_precipitation_records(main: &mut WeatherData, other: &WeatherData) {
    for ((region, year), prcp) in &other.precipitation_accum {
        let entry = main
            .precipitation_accum
            .entry((*region, *year))
            .or_insert(0.0);
        *entry += prcp;
    }
}

/// Combina los datos de temperatura promedio mensual de `other` en `main`, sumando
/// los acumulados y contadores de las regiones, años y meses iguales.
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
