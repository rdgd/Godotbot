use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Quiet,
    Normal,
    Verbose,
}

static LOG_LEVEL: OnceLock<LogLevel> = OnceLock::new();

pub fn init(level: LogLevel) {
    LOG_LEVEL.set(level).ok();
}

pub fn get_level() -> LogLevel {
    *LOG_LEVEL.get().unwrap_or(&LogLevel::Normal)
}

pub fn verbose(msg: &str) {
    if get_level() >= LogLevel::Verbose {
        println!("{}", msg);
    }
}

pub fn info(msg: &str) {
    if get_level() >= LogLevel::Normal {
        println!("{}", msg);
    }
}

pub fn success(msg: &str) {
    if get_level() >= LogLevel::Normal {
        println!("✓ {}", msg);
    }
}

pub fn warning(msg: &str) {
    if get_level() >= LogLevel::Normal {
        eprintln!("⚠ Warning: {}", msg);
    }
}

pub fn error(msg: &str) {
    eprintln!("✗ Error: {}", msg);
}

pub fn downloading(msg: &str) {
    if get_level() >= LogLevel::Normal {
        println!("⬇ {}", msg);
    }
}
