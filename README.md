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

**example_launch.yaml**
```yaml
java:
    jvm_options:
        - "-Xmx1g"
    main_class: test.Main
    classpath:
        - main.jar
        - libs/*

logging:
    appenders:
        file_logger:
            kind: file
            path: "example_launch.log"
            append: false
            encoder:
                pattern: "{d(%F %T.%3f)} [{l}]: {m}{n}"
    root:
        level: info
        appenders:
            - file_logger
```

## Configuration File

A yaml file with the following main entries:

- `java` *required*  
  Parameter for launching the JavaVM and application.
- `logging` *optional*  
  Logging configuration for the launcher itself. Supports all options log4rs provide except the `refresh_rate` option.  
  The configuration must be placed in the `logging` element instead of the yaml file top level.  
  See [log4rs](https://docs.rs/log4rs/latest/log4rs/) for details.  
  If not set, logging is disabled. Errors are always output to the standard error output.

### java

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
