use std::fmt::Display;

pub use bevy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum LoggingLevel {
    #[default]
    Info,
    Warn,
    Error,
}

#[derive(Default)]
pub struct LoggingPlugin {
    pub level: LoggingLevel,
}

#[derive(Debug, Resource)]
pub struct Logger(pub LoggingLevel);

impl Display for LoggingLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Info => write!(f, "info"),
            Self::Warn => write!(f, "warn"),
            Self::Error => write!(f, "error"),
        }
    }
}

impl Logger {
    pub fn log(&self, level: LoggingLevel, msg: impl Display) {
        if level < self.0 {
            return;
        }
        eprintln!("[{level}] [client] {msg}");
    }

    pub fn info(&self, msg: impl Display) {
        self.log(LoggingLevel::Info, msg);
    }

    #[allow(unused)]
    pub fn warn(&self, msg: impl Display) {
        self.log(LoggingLevel::Warn, msg);
    }

    #[allow(unused)]
    pub fn error(&self, msg: impl Display) {
        self.log(LoggingLevel::Error, msg);
    }
}

impl Plugin for LoggingPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Logger(self.level));
    }
}
