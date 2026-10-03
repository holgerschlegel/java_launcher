use anyhow::{Context, Result}; 
use jni::{InitArgs, InitArgsBuilder, JNIVersion, JavaVM, jni_str, jni_sig};
use jni::objects::{JClass, JObjectArray, JString, JValue};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::{DirEntry, WalkDir};

use crate::config::AppConfig;

/// name of the dynamic Java library file
#[cfg(target_os = "windows")]
const JVM_LIBRARY_NAME: &str = "jvm.dll";
#[cfg(not(target_os = "windows"))]
const JVM_LIBRARY_NAME: &str = "libjvm.so";

/// path separator, used for classpath
#[cfg(target_os = "windows")]
const PATH_SEPARATOR: &str = ";";
#[cfg(not(target_os = "windows"))]
const PATH_SEPARATOR: &str = ":";

/// Creates the JavaVM and calls the specified main method.
pub fn run_jvm(app_config: &AppConfig) -> Result<()> {
    log::info!("Config: {:?}", app_config);

    let jvm_path = find_jvm_library_path(app_config)?;
    log::info!("JavaVM library path: {}", jvm_path.display());

    let init_args = build_jvm_args(app_config)?;
    log::info!("JavaVM init args: {:?}", init_args);

    // launch jvm and attach main thread
    let jvm = JavaVM::with_libjvm(init_args, || Ok(jvm_path))?;
    jvm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let java_version = env.version()?;
        log::info!("JavaVM created: version {}.{}", java_version.major(), java_version.minor());

        call_main_method(env, app_config)?;
        Ok(())
    })?;

    // destroy jvm, blocks until all java threads are down
    if let Err(err) = unsafe { jvm.destroy() } {
        anyhow::bail!("Failed to destroy JavaVM: {:?}", err);
    }
    log::info!("JavaVM destroyed");

    Ok(())
}

fn find_jvm_library_path(app_config: &AppConfig) -> Result<PathBuf> {
    let base: PathBuf;
    if let Some(runtime) = app_config.runtime.as_ref() {
        base = PathBuf::from(runtime);
    } else {
        let home = env::var("JAVA_HOME").context("Environment variable JAVA_HOME not set")?;
        base = PathBuf::from(home);
    }

    let path = find_file(&base, JVM_LIBRARY_NAME)
            .ok_or_else(|| anyhow::anyhow!("Failed to find jvm runtime '{}' library in '{}'", JVM_LIBRARY_NAME, base.display()))?;
    Ok(path)
}

fn build_jvm_args(app_config: &AppConfig) -> Result<InitArgs<'_>>{
    let mut builder = InitArgsBuilder::new()
            .version(JNIVersion::V9)
            .ignore_unrecognized(true);

    for opt in app_config.jvm_options.iter() {
        builder = builder.option(opt.as_str());
    }

    if !app_config.classpath.is_empty() {
        // expand classpath entries for directories as the standard java launcher does
        let mut classpath_entries = Vec::new();
        for entry in app_config.classpath.iter() {
            expand_classpath_entry(&entry, &mut classpath_entries);
        }
        builder = builder.option(format!("-Djava.class.path={}", classpath_entries.join(PATH_SEPARATOR)));
    }

    let args = builder.build().context("Failed to build jvm init args")?;
    Ok(args)
}

fn call_main_method(env: &mut jni::Env, app_config: &AppConfig) -> jni::errors::Result<()> {
    log::info!("Java main class: {}", app_config.main_class);

    // collect program arguments: first those from the launcher config, then those passed via command line
    let mut args: Vec<String> = app_config.program_args.clone();
    args.extend(env::args().skip(1));
    log::info!("Java main args: {:?}", args);

    // and convert into java String[]
    let empty_jstring = JString::from_str(env, "")?;
    let java_args_array = JObjectArray::<JString>::new(env, args.len(), &empty_jstring)?;
    for (idx, text) in args.into_iter().enumerate() {
        let java_string = env.new_string(text)?;
        java_args_array.set_element(env, idx, java_string)?;
    }

    // call main method of main class
    let main_class_jstring = JString::from_str(env, app_config.main_class.clone())?;
    let main_class_jclass = JClass::for_name(env, main_class_jstring)?;
    let main_method_args = [JValue::Object(java_args_array.as_ref())];
    env.call_static_method(main_class_jclass, jni_str!("main"), jni_sig!("([Ljava/lang/String;)V"), &main_method_args)?;

    Ok(())
}

fn find_file(base: &Path, file: &str) -> Option<PathBuf> {
    let walker = WalkDir::new(base);

    for entry in walker.into_iter().filter_map(|e| e.ok()).filter(|e| !is_hidden(e)) {
        if entry.file_type().is_file() && entry.file_name() == file {
            return Some(entry.into_path());
        }
    }
    None
}

fn is_hidden(entry: &DirEntry) -> bool {
    entry.file_name().to_str().map(|s| s.starts_with(".")).unwrap_or(false)
}

fn expand_classpath_entry(input: &str, output: &mut Vec<String>) {
    if input.ends_with("/*") || input.ends_with(r"\*") {
        // directory, add every jar file in the directory, not recursive
        let base_dir = &input[..input.len() - 2];
        if let Ok(entries) = fs::read_dir(base_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_file() {
                    if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
                        if ext.eq_ignore_ascii_case("jar") {
                            if let Some(path_str) = path.to_str() {
                                output.push(path_str.to_string());
                            }
                        }
                    }
                }
            }
        }
    } else {
        // single file, add as-is
        output.push(input.to_string());
    }
}
