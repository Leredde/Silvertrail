use config::{Config, ConfigError, File};
use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Climb {
    pub slope_percents: f64,
    pub length_meters: u32,
}

#[derive(Deserialize)]
pub struct Path {
    pub climb: Climb,
}

impl Path {
    /// # Panics
    ///
    /// Panics if [`Path`](crate::path::Path) fails to build.
    ///
    /// # Errors
    ///
    /// Will return `ConfigError` if `config::config::Config` fail to build
    pub fn build(config_file_path: &str) -> Result<Self, ConfigError> {
        let config = Config::builder()
            .add_source(File::with_name(config_file_path))
            .build()?;

        config.try_deserialize()
    }
}
