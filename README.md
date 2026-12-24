# Java Launcher

A simple Linux native launcher for Java applications. I mainly created it to prevent KDE’s taskbar from grouping multiple Java applications under a single icon.

My first project using Rust.


## Features

- Single executable to be copied instead of rebuilding for each application
- Simple YAML configuration file to control the launcher
- Changes working directory to the directory of the launcher executable


## Todos

- Java module support, something I'm currently not using
- There are some more ideas.


## Setup Launcher

Just copy/rename the launcher executable to a suitable name.  
Create a YAML file with the same name and the suffix `_launch.yaml` to configure the launcher.
If the executable name is `myapp`, it will read the configuration file `myapp_launch.yaml`.

Place the configuration file in the directory of the launcher executable or in a direct subdirectory.
If it exists, the configuration file in the launcher executable directory is used.
Otherwise, subdirectories are searched (not recursively) and the first matching file is used.
The launcher log output, if enabled, contains the path of the used configuration file.

**example_launch.yaml**
```yaml
jvm_options:
    - "-Xmx1g"
main_class: test.Main
classpath:
    - main.jar
    - libs/*
```

## Configuration File

A YAML file with the following main entries:

- `runtime` *optional*  
  Directory of the Java runtime to use. Can be a path relative to the directory of the launcher executable, like `jre`, or an absolute path.
  If not set or set to `JAVA_HOME` the value of the environment variable `JAVA_HOME` is used.  
  The JVM library (`libjvm.so` on Linux or `jvm.dll` on Windows) is searched in the specified location or any subdirectories. The launcher fails if the JVM library is not found.
- `jvm_options` *optional*  
  List of Java options. Must use the same format as for the `java` command, including the leading hyphen character.
- `main_class` *required*  
  Fully qualified name of the main class.
- `classpath` *required*  
  List of classpath entries. Supports all forms that are supported by the used Java runtime. Examples:
  - A single JAR file: `myapp.jar`
  - All files in a directory: `libs/*`
- `program_args` *optional*  
  List of arguments to always pass to the Java main method. Arguments passed to the launcher are added after these arguments.

- `log_level` *optional*  
  If set, a launcher log file is created using the specified log level. Allowed values are `off`, `error`, `warn`, `info`, or `debug`.
  The log file is named like the launcher configuration file, with the `.log` extension instead of `.yaml`. Any existing file with that name is overwritten when the launcher starts.
  If not set, no log file is written. Errors are always output to the standard error output.
- `log_directory` *optional*  
  If set, the launcher log file is written in the specified directory. The directory can be absolute or relative to the launcher executable directory.
  If not set, the launcher log file is created in the launcher executable directory.

## License

Licensed under the Apache License, Version 2.0 ([LICENSE](LICENSE) or <https://www.apache.org/licenses/LICENSE-2.0>).

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
licensed as above, without any additional terms or conditions.
