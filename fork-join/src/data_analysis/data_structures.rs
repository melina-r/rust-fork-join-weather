use serde::Deserialize;
use std::fmt::Display;

#[derive(Debug, Deserialize, Clone)]
pub struct WeatherRecord {
    #[serde(rename = "DATE")]
    pub date: String,
    pub tmax: Option<f64>,
    pub tmin: Option<f64>,
    pub prcp: Option<f64>,
    pub latitude: f64,
    pub longitude: f64,
}

#[derive(Eq, Hash, PartialEq, Debug, Clone, Copy)]
pub enum Region {
    Northwest, // lat >= 40 and lon < -100
    Southwest, // lat < 40 and lon < -100
    Northeast, // lat >= 40 and lon >= -100
    Southeast, // lat < 40 and lon >= -100
}

impl Display for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let region_str = match self {
            Region::Northwest => "Northwest",
            Region::Southwest => "Southwest",
            Region::Northeast => "Northeast",
            Region::Southeast => "Southeast",
        };
        write!(f, "{}", region_str)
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
    pub precipitation_accum: std::collections::HashMap<(Region, u16), f64>, // (Region, Year): PrecipitationAccumulation
    pub monthly_avg_temps: std::collections::HashMap<(Region, u8), TemperatureRecord>, // HashMap<TemperatureRecord>
}
