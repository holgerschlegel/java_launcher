use anyhow::{Context, Result}; 
use jni::{InitArgs, InitArgsBuilder, JNIVersion, JavaVM, jni_str, jni_sig};
use jni::objects::{JClass, JObjectArray, JString, JValue};
use std::env;
use std::path::{PathBuf};
use walkdir::{DirEntry, WalkDir};

use crate::config::JavaConfig;

/// name of the dynamic Java library file
const JVM_LIBRARY_NAME: &str = "libjvm.so";
/// path separator, used for classpath
const PATH_SEPARATOR: &str = ":";

/// Creates the JavaVM and calls the specified main method.
pub fn run_jvm(java_config: &JavaConfig) -> Result<()> {
    log::info!("Java config: {:?}", java_config);

    let jvm_path = find_jvm_library_path(&java_config.runtime)?;
    log::info!("JavaVM library path: {:?}", jvm_path);

    let init_args = build_jvm_args(java_config)?;
    log::info!("JavaVM init args: {:?}", init_args);

    // launch jvm and attach main thread
    let jvm = JavaVM::with_libjvm(init_args, || Ok(jvm_path))?;
    jvm.attach_current_thread(|env| -> jni::errors::Result<()> {
        let java_version = env.version()?;
        log::info!("JavaVM created: version {:?}.{:?}", java_version.major(), java_version.minor());

        call_main_method(env, &java_config)?;
        Ok(())
    })?;

    // destroy jvm, blocks until all java threads are down
    if let Err(err) = unsafe { jvm.destroy() } {
        anyhow::bail!("Failed to destroy JavaVM: {:?}", err);
    }
    log::info!("JavaVM destroyed");

    Ok(())
}

fn find_jvm_library_path(runtime: &str) -> Result<PathBuf> {
    // try to find jvm library using given runtime value
    let base: PathBuf;
    let mut fallback = false;
    if runtime.is_empty() || runtime == "." {
        base = env::current_exe().context("Failed to find current executable")?;
        fallback = runtime.is_empty();
    } else if runtime == "JAVA_HOME" {
        let home = env::var("JAVA_HOME").context("Environment variable JAVA_HOME not set")?;
        base = PathBuf::from(home);
    } else {
        base = PathBuf::from(runtime);
    }
    let mut path = find_file(base.to_str().unwrap_or(""), JVM_LIBRARY_NAME);

    // if needed try again using JAVA_HOME as fallback
    if path.is_none() && fallback {
        let home = env::var("JAVA_HOME").context("Environment variable JAVA_HOME not set for fallback")?;
        path = find_file(&home, JVM_LIBRARY_NAME);
    }

    path.ok_or_else(|| {
        anyhow::anyhow!("Failed to find jvm runtime '{}' library in '{}'", JVM_LIBRARY_NAME, runtime)
    })
}

fn build_jvm_args(java_config: &JavaConfig) -> Result<InitArgs<'_>>{
    let mut builder = InitArgsBuilder::new()
            .version(JNIVersion::V9)
            .ignore_unrecognized(true);

    for opt in &java_config.jvm_options {
        builder = builder.option(opt.as_str());
    }

    if !&java_config.classpath.is_empty() {
        builder = builder.option(format!("-Djava.class.path={}", &java_config.classpath.join(PATH_SEPARATOR)));
    }

    let args = builder.build().context("Failed to build jvm init args")?;
    Ok(args)
}

fn call_main_method(env: &mut jni::Env, java_config: &JavaConfig) -> jni::errors::Result<()> {
    log::info!("Java main class: {:?}", java_config.main_class);

    // collect program arguments: first those from the launcher config, then those passed via command line
    let mut args: Vec<String> = java_config.program_args.clone();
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
    let main_class_jstring = JString::from_str(env, java_config.main_class.clone())?;
    let main_class_jclass = JClass::for_name(env, main_class_jstring)?;
    let main_method_args = [JValue::Object(java_args_array.as_ref())];
    env.call_static_method(main_class_jclass, jni_str!("main"), jni_sig!("([Ljava/lang/String;)V"), &main_method_args)?;

    Ok(())
}

fn find_file(base: &str, file: &str) -> Option<PathBuf> {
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
