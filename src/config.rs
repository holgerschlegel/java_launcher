use log::LevelFilter;
use serde::{Deserialize};

// Serde Referenz: https://serde.rs/

/// Application configuration.
#[derive(Debug, Deserialize)]
pub struct AppConfig {

    pub runtime: Option<String>,

    #[serde(default)]
    pub jvm_options: Vec<String>,

    pub main_class: String,

    pub classpath: Vec<String>,

    #[serde(default)]
    pub program_args: Vec<String>,

    pub log_level: Option<LevelFilter>,

    pub log_directory: Option<String>,
}
