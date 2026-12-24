# Java Launcher

A simple linux native launcher for java applications. I mainly created it to prevent KDE taskbar grouping multipe different java applications into a single icon.

My first project using Rust ...


## Features

- Single executable to be copied instead of rebuild for each application
- Simple yaml configuration file to control the launcher
- Changes working directory to the directory of the launcher executable


## Todos

- Java module support, something I'm currently not using
- There are some more ideas ...


## Setup Launcher

Just copy/rename the launcher executable to a suitable name.  
Create a yaml file with the same name and the suffix `_launch.yaml` to configure the launcher.  
If the executable name is `myapp` it will read the configuration file `myapp_launch.yaml`.

Place the configuration file in the directory of the launcher executable or in a direct subdirectory.
If it exists, the configuration file in the launcher executable directory is used.
Otherwise, subdirectories are searched (not recursive) and the first found file with the matching name is used.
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

A yaml file with the following main entries:

- `runtime` *optional*  
  Directory of the java runtime to use. Can be a path relative to the directory of the laucher executable like `jre` or an absolute path.  
  If not set or set to `JAVA_HOME` the value of the environment variable `JAVA_HOME` is used.  
  The jvm library `libjvm.so` is searched in the specified location or any subdirectories. The launcher fails if the jvm library is not found.
- `jvm_options` *optional*  
  List of java options. Must use the same format as for the `java` command, including the leading hyphen character.
- `main_class` *required*  
  Full qualified name of the main class.
- `classpath` *required*  
  List of classpath entries. Supports all forms that are supported by the used java runtime. Examples:
  - A single jar file: `myapp.jar`
  - All files in a directory: `libs/*`
- `program_args` *optional*  
  List of arguments to always pass to the java main method. Arguments passed to the launcher are added after this arguments.

- `log_level` *optional*  
  If set, a launcher log file is create using the specified log level. Allowed values are `off`, `error`, `warn`, `info`, or `debug`.  
  The log file is named as the launcher configuration file but with extension `.log` instead of `.yaml`. Any existing file with that name is overwritten on launcher start.  
  If not set, no log file is written. Errors are always output to the standard error output.
- `log_directory` *optional*  
  If set, the launcher log file is written in the specified directory. The directory can be absolute or relative to the launcher executable directory.
  If not set, the launcher log file is created written in the launcher executable directory.

## License

Licensed under the Apache License, Version 2.0 ([LICENSE](LICENSE) or <https://apache.org>).

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
licensed as above, without any additional terms or conditions.
