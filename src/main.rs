// disable windows console being opened on Windows builds
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use anyhow::{Context, Result}; 
use log4rs;
use log4rs::append::file::FileAppender;
use log4rs::config::{Appender, Config, Root};
use log4rs::encode::pattern::PatternEncoder;
use std::env;
use std::fs::File;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::config::AppConfig;

mod config;
mod java;

/// Java Launcher main entry point
fn main() -> Result<()> {
    let exe_path = env::current_exe()
            .context("Failed to find current executable")?;
    let config_path = get_config_path(&exe_path);
    let app_config = load_config(&config_path)?;

    init_logging(&exe_path, &app_config);
    let exe_version = env!("CARGO_PKG_VERSION");
    log::info!("Starting Java Laucher {exe_version} with config: {}", config_path.display());

    if let Err(err) = run(&exe_path, &app_config) {
        log::error!("{:?}", err);
        return Err(err); 
    }
    Ok(())
}

// separated run function for error handling purpose
fn run(exe_path: &Path, app_config: &AppConfig) -> Result<()> {
    if let Some(home) = exe_path.parent() {
        if env::set_current_dir(home).is_ok() {
            log::info!("Set working directory: {}", home.display())
        }
    }

    java::run_jvm(app_config)?;

    Ok(())
}

// using file name suffix starting with "_launch" to prevent collision with extra java application files
const FILE_SUFFIX_LAUNCH_CONFIG: &str = "_launch.yaml";
const FILE_SUFFIX_LAUNCH_LOG: &str = "_launch.log";

fn init_logging(exe_path: &Path, app_config: &AppConfig) {
    if let Some(log_level) = app_config.log_level {
        let log_path = get_log_path(exe_path, app_config.log_directory.as_ref());
        let log_appender = FileAppender::builder()
                .append(false)
                .encoder(Box::new(PatternEncoder::new("{d(%F %T.%3f)} [{l}]: {m}{n}")))
                .build(log_path)
                .unwrap();

        let config = Config::builder()
                .appender(Appender::builder().build("file_logger", Box::new(log_appender)))
                .build(Root::builder().appender("file_logger").build(log_level))
                .unwrap();

        log4rs::init_config(config)
                .expect("Failed to initialize log4rs logging");
    }
}

fn get_log_path(exe_path: &Path, log_directory: Option<&String>) -> PathBuf {
    let directory = exe_path.parent().expect("No directory");
    let directory = if let Some(log_dir) = log_directory {
        // if relative, append log_dir to executable directory
        // if absolute, use log_dir as-is
        directory.join(log_dir)
    } else {
        directory.to_path_buf()
    };

    // always use executable name with specific suffix as file name
    let mut log_file_name = exe_path.file_name().expect("No file name").to_os_string();
    log_file_name.push(FILE_SUFFIX_LAUNCH_LOG);

    directory.join(log_file_name)
}

fn get_config_path(exe_path: &Path) -> PathBuf {
    // with_extension("") to remove the ".exe" on windows
    let mut file_name = exe_path.with_extension("").file_name().expect("No file name").to_os_string();
    file_name.push(FILE_SUFFIX_LAUNCH_CONFIG);

    // use default file if it exists
    let default_path = exe_path.with_file_name(&file_name);
    if default_path.is_file() {
        return default_path;
    }

    // not found, search for the file in direct subdirectories
    if let Some(parent_dir) = exe_path.parent() {
        let found = WalkDir::new(parent_dir).min_depth(2).max_depth(2)
            .into_iter()
            .filter_map(|e| e.ok())
            //?Versteckte Ordner ignorieren? Dann: .filter(|e| !is_hidden(e))
            .find(|e| e.file_type().is_file() && e.file_name() == file_name);
        if let Some(entry) = found {
            return entry.into_path();
        }
    }

    // not found in subdirectories, return not found default file
    default_path
}

fn load_config(path: &Path) -> Result<AppConfig> {
    let file = File::open(path)
            .with_context(|| format!("Failed to read configuration file {}", path.display()))?;
    let app_config: AppConfig = yaml_serde::from_reader(&file)
            .with_context(|| format!("Failed to read configuration file {}", path.display()))?;
    Ok(app_config)
}
