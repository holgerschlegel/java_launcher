use log4rs::config::RawConfig;
use serde::{Deserialize};

//Serde Referenz: https://serde.rs/

/// Application configuration.
#[derive(Debug, Deserialize)]
pub struct AppConfig {

    pub java: JavaConfig,
    pub logging: Option<RawConfig>,
}

// Java configuration.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JavaConfig {

    #[serde(default)]
    pub runtime: String,
    #[serde(default)]
    pub jvm_options: Vec<String>,
    pub main_class: String,
    pub classpath: Vec<String>,
    #[serde(default)]
    pub program_args: Vec<String>,
}
