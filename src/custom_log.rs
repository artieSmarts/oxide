//! Custom logging system to replace external log crate
//! Fortress-level security requires no external logging dependencies

/// Log levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

/// Log record
pub struct Record<'a> {
    pub level: Level,
    pub target: &'a str,
    pub args: std::fmt::Arguments<'a>,
    pub module_path: Option<&'a str>,
    pub file: Option<&'a str>,
    pub line: Option<u32>,
}

/// Logger trait
pub trait Log: Send + Sync {
    unsafe fn enabled(&self, metadata: &Metadata) -> bool;
    unsafe fn log(&self, record: &Record);
    unsafe fn flush(&self);
}

/// Metadata for log records
pub struct Metadata<'a> {
    pub level: Level,
    pub target: &'a str,
}

/// Builder for log records
pub struct RecordBuilder<'a> {
    record: Record<'a>,
}

impl<'a> RecordBuilder<'a> {
    pub unsafe fn new(level: Level, target: &'a str, args: std::fmt::Arguments<'a>) -> Self {
        Self {
            record: Record {
                level,
                target,
                args,
                module_path: None,
                file: None,
                line: None,
            },
        }
    }

    pub unsafe fn module_path(mut self, module_path: &'a str) -> Self {
        self.record.module_path = Some(module_path);
        self
    }

    pub unsafe fn file(mut self, file: &'a str) -> Self {
        self.record.file = Some(file);
        self
    }

    pub unsafe fn line(mut self, line: u32) -> Self {
        self.record.line = Some(line);
        self
    }

    pub unsafe fn build(self) -> Record<'a> {
        self.record
    }
}

/// Global logger
static mut LOGGER: Option<&'static dyn Log> = None;

/// Set the global logger
pub unsafe fn set_logger(logger: &'static dyn Log) -> Result<(), SetLoggerError> {
    unsafe {
        if LOGGER.is_some() {
            return Err(SetLoggerError(()));
        }
        LOGGER = Some(logger);
        Ok(())
    }
}

/// Get the maximum log level
pub unsafe fn max_level() -> LevelFilter {
    LevelFilter::Info // Default to Info level
}

/// Set the maximum log level
pub unsafe fn set_max_level(_level: LevelFilter) {
    // No-op for now
}

/// Logger setter error
#[derive(Debug)]
pub struct SetLoggerError(());

/// Level filter
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LevelFilter {
    Off,
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

/// Simple console logger implementation
pub struct ConsoleLogger;

impl ConsoleLogger {
    pub const unsafe fn new() -> Self {
        Self
    }
}

impl Log for ConsoleLogger {
    unsafe fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level <= Level::Info
    }

    unsafe fn log(&self, record: &Record) {
        if !self.enabled(&Metadata {
            level: record.level,
            target: record.target,
        }) {
            return;
        }

        let level_str = match record.level {
            Level::Error => "ERROR",
            Level::Warn => "WARN",
            Level::Info => "INFO",
            Level::Debug => "DEBUG",
            Level::Trace => "TRACE",
        };

        let target = if record.target.is_empty() {
            record.module_path.unwrap_or("unknown")
        } else {
            record.target
        };

        eprintln!("[{}] {}: {}", level_str, target, record.args);
    }

    unsafe fn flush(&self) {
        // No-op for console logger
    }
}

/// Static logger instance
static CONSOLE_LOGGER: ConsoleLogger = unsafe { ConsoleLogger::new() };

/// Initialize the logger
pub unsafe fn init() -> Result<(), SetLoggerError> {
    set_logger(&CONSOLE_LOGGER)
}

/// Log macros
#[macro_export]
macro_rules! error {
    (target: $target:expr, $($arg:tt)*) => {
        let lvl = $crate::custom_log::Level::Error;
        if lvl <= $crate::custom_log::Level::Info {
            let record = unsafe {
                $crate::custom_log::RecordBuilder::new(lvl, $target, format_args!($($arg)*))
                    .module_path(module_path!())
                    .file(file!())
                    .line(line!())
                    .build()
            };
            unsafe { $crate::custom_log::logger().log(&record); }
        }
    };
    ($($arg:tt)*) => {
        let lvl = $crate::custom_log::Level::Error;
        if lvl <= $crate::custom_log::Level::Info {
            let record = unsafe {
                $crate::custom_log::RecordBuilder::new(lvl, module_path!(), format_args!($($arg)*))
                    .module_path(module_path!())
                    .file(file!())
                    .line(line!())
                    .build()
            };
            unsafe { $crate::custom_log::logger().log(&record); }
        }
    };
}

#[macro_export]
macro_rules! warn {
    (target: $target:expr, $($arg:tt)*) => {
        let lvl = $crate::custom_log::Level::Warn;
        if lvl <= $crate::custom_log::Level::Info {
            let record = unsafe {
                $crate::custom_log::RecordBuilder::new(lvl, $target, format_args!($($arg)*))
                    .module_path(module_path!())
                    .file(file!())
                    .line(line!())
                    .build()
            };
            unsafe { $crate::custom_log::logger().log(&record); }
        }
    };
    ($($arg:tt)*) => {
        let lvl = $crate::custom_log::Level::Warn;
        if lvl <= $crate::custom_log::Level::Info {
            let record = unsafe {
                $crate::custom_log::RecordBuilder::new(lvl, module_path!(), format_args!($($arg)*))
                    .module_path(module_path!())
                    .file(file!())
                    .line(line!())
                    .build()
            };
            unsafe { $crate::custom_log::logger().log(&record); }
        }
    };
}

#[macro_export]
macro_rules! info {
    (target: $target:expr, $($arg:tt)*) => {
        let lvl = $crate::custom_log::Level::Info;
        if lvl <= $crate::custom_log::Level::Info {
            let record = unsafe {
                $crate::custom_log::RecordBuilder::new(lvl, $target, format_args!($($arg)*))
                    .module_path(module_path!())
                    .file(file!())
                    .line(line!())
                    .build()
            };
            unsafe { $crate::custom_log::logger().log(&record); }
        }
    };
    ($($arg:tt)*) => {
        let lvl = $crate::custom_log::Level::Info;
        if lvl <= $crate::custom_log::Level::Info {
            let record = unsafe {
                $crate::custom_log::RecordBuilder::new(lvl, module_path!(), format_args!($($arg)*))
                    .module_path(module_path!())
                    .file(file!())
                    .line(line!())
                    .build()
            };
            unsafe { $crate::custom_log::logger().log(&record); }
        }
    };
}

#[macro_export]
macro_rules! debug {
    (target: $target:expr, $($arg:tt)*) => {
        let lvl = $crate::custom_log::Level::Debug;
        if lvl <= $crate::custom_log::Level::Info {
            let record = unsafe {
                $crate::custom_log::RecordBuilder::new(lvl, $target, format_args!($($arg)*))
                    .module_path(module_path!())
                    .file(file!())
                    .line(line!())
                    .build()
            };
            unsafe { $crate::custom_log::logger().log(&record); }
        }
    };
    ($($arg:tt)*) => {
        let lvl = $crate::custom_log::Level::Debug;
        if lvl <= $crate::custom_log::Level::Info {
            let record = unsafe {
                $crate::custom_log::RecordBuilder::new(lvl, module_path!(), format_args!($($arg)*))
                    .module_path(module_path!())
                    .file(file!())
                    .line(line!())
                    .build()
            };
            unsafe { $crate::custom_log::logger().log(&record); }
        }
    };
}

#[macro_export]
macro_rules! trace {
    (target: $target:expr, $($arg:tt)*) => {
        let lvl = $crate::custom_log::Level::Trace;
        if lvl <= $crate::custom_log::Level::Info {
            let record = unsafe {
                $crate::custom_log::RecordBuilder::new(lvl, $target, format_args!($($arg)*))
                    .module_path(module_path!())
                    .file(file!())
                    .line(line!())
                    .build()
            };
            unsafe { $crate::custom_log::logger().log(&record); }
        }
    };
    ($($arg:tt)*) => {
        let lvl = $crate::custom_log::Level::Trace;
        if lvl <= $crate::custom_log::Level::Info {
            let record = unsafe {
                $crate::custom_log::RecordBuilder::new(lvl, module_path!(), format_args!($($arg)*))
                    .module_path(module_path!())
                    .file(file!())
                    .line(line!())
                    .build()
            };
            unsafe { $crate::custom_log::logger().log(&record); }
        }
    };
}

#[macro_export]
macro_rules! log {
    (target: $target:expr, $lvl:expr, $($arg:tt)*) => {
        let lvl = $lvl;
        if lvl <= $crate::custom_log::Level::Info {
            let record = unsafe {
                $crate::custom_log::RecordBuilder::new(lvl, $target, format_args!($($arg)*))
                    .module_path(module_path!())
                    .file(file!())
                    .line(line!())
                    .build()
            };
            unsafe { $crate::custom_log::logger().log(&record); }
        }
    };
    ($lvl:expr, $($arg:tt)*) => {
        let lvl = $lvl;
        if lvl <= $crate::custom_log::Level::Info {
            let record = unsafe {
                $crate::custom_log::RecordBuilder::new(lvl, module_path!(), format_args!($($arg)*))
                    .module_path(module_path!())
                    .file(file!())
                    .line(line!())
                    .build()
            };
            unsafe { $crate::custom_log::logger().log(&record); }
        }
    };
}

/// Get the current logger
pub unsafe fn logger() -> &'static dyn Log {
    unsafe { LOGGER.unwrap_or(&CONSOLE_LOGGER) }
}
