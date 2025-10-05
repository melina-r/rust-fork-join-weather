use std::fmt;
use serde::Deserialize;
use chrono::NaiveDate;

#[derive(Debug, Deserialize, Clone)]
pub struct WeatherRecord {
    pub id: String,
    #[serde(rename = "DATE")]
    pub date: String,
    pub tmax: Option<f64>,
    pub tmin: Option<f64>,
    pub evap: Option<f64>,
    pub prcp: Option<f64>,
    pub latitude: f64,
    pub longitude: f64,
    pub elevation: f64,
}

#[derive(Eq, Hash, PartialEq)]
#[derive(Debug, Clone, Copy)]
pub enum Region {
    Northwest, // lat >= 40 and lon < -100
    Southwest, // lat < 40 and lon < -100
    Northeast, // lat >= 40 and lon >= -100
    Southeast  // lat < 40 and lon >= -100
}

// Fechas de las temperaturas extremas máxima y mínima para una estación <- HashMap<StationID, ExtremeTemperature>
#[derive(Debug)]
pub struct ExtremeTemperature {
    pub max_temperatures: Vec<ExtremeTemperatureEntry>,
    pub min_temperatures: Vec<ExtremeTemperatureEntry>,
}

#[derive(Debug)]
#[derive(Clone)]
pub struct ExtremeTemperatureEntry {
    pub date: NaiveDate,
    pub temperature: f64,
    pub id: String,
}

impl PartialEq<Self> for ExtremeTemperatureEntry {
    fn eq(&self, other: &Self) -> bool {
        self.temperature == other.temperature
    }
}

impl PartialOrd for ExtremeTemperatureEntry {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.temperature.partial_cmp(&other.temperature)
    }
}

// Temperatura promedio mensual por región, mes y año <- HashMap<(Region, Year, Month), TemperaturesRecords>
#[derive(Debug)]
pub struct TemperatureRecord {
    pub total_tmax: f64,
    pub total_tmin: f64,
    pub count: u32,
}

#[derive(Debug)]
pub struct WeatherData {
    pub extreme_temps: ExtremeTemperature,
    pub precipitation_accum: std::collections::HashMap<(Region, u16), f64>, // (Region, Year): PrecipitationAccumulation
    pub monthly_avg_temps: std::collections::HashMap<(Region, u8), TemperatureRecord>, // HashMap<TemperatureRecord>
}
