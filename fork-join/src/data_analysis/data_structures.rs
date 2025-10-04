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

pub enum Region {
    Northwest, // lat >= 40 and lon < -100
    Southwest, // lat < 40 and lon < -100
    Northeast, // lat >= 40 and lon >= -100
    Southeast  // lat < 40 and lon >= -100
}

pub struct ExtremeTemperature {
    pub date_max: NaiveDate,
    pub date_min: NaiveDate,
    pub max_temperature: f64,
    pub min_temperature: f64,
}
pub struct PrecipitationAccumulation {
    pub region: Region,
    pub total_precipitation: f64,
    pub year: u8,
}

pub struct MonthlyAverageTemperature {
    pub region: Region,
    pub month: u8,
    pub year: u8,
    pub average_tmax: f64,
    pub average_tmin: f64,
}
