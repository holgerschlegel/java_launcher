use anyhow::{Context, Result}; 
use log4rs;
use std::env;
use std::fs::File;
use std::path::{Path, PathBuf};

use crate::config::AppConfig;

mod config;
mod java;

/// Java Launcher main entry point
fn main() -> Result<()> {
    let config_path = get_config_path()?;
    let app_config = load_config(&config_path)?;

    if let Err(err) = run(&config_path, app_config) {
        log::error!("{:?}", err);
        return Err(err); 
    }
    Ok(())
}

fn run(config_path: &Path, app_config: AppConfig) -> Result<()> {
    let exe_version = env!("CARGO_PKG_VERSION");
    
    if let Some(logging_config) = app_config.logging {
        log4rs::config::init_raw_config(logging_config)
                .expect("Failed to initialize log4rs logging");
    }
    log::info!("Starting Java Laucher {exe_version} with config: {:?}", config_path.display());

    if let Some(home) = config_path.parent() {
        if env::set_current_dir(home).is_ok() {
            log::info!("Set working directory: {:?}", home.display())
        }
    }

    java::run_jvm(&app_config.java)?;

    log::info!("Exiting Java Laucher");
    Ok(())
}

const LAUNCHER_CONFIG_SUFFIX: &str = "_launch.yaml";

fn get_config_path() -> Result<PathBuf> {
    let exe_path = env::current_exe()
            .context("Failed to find current executable")?;

    // config file for executable "abc" is "abc_launch.yaml" to prevent collision with java application config file
    let mut config_file_name = exe_path.file_name()
            .expect("Executable with no file name?")
            .to_os_string();
    config_file_name.push(LAUNCHER_CONFIG_SUFFIX);
    let config_path = exe_path.with_file_name(config_file_name);

    Ok(config_path)
}

fn load_config(path: &Path) -> Result<AppConfig> {
    let file = File::open(path)
            .with_context(|| format!("Failed to read configuration file {}", path.display()))?;
    let app_config: AppConfig = yaml_serde::from_reader(&file)
            .with_context(|| format!("Failed to read configuration file {}", path.display()))?;
    Ok(app_config)
}
