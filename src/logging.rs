use std::io::Write;

use chrono::Local;
use env_logger::Builder;
use log::Level;

pub fn init_logging() {
    let mut builder = Builder::from_env(env_logger::Env::default().default_filter_or("info"));

    builder.format(|buf, record| {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
        let level = colorize_level(record.level());
        writeln!(buf, "[{}][{}] {}", timestamp, level, record.args())
    });

    builder.init();
}

fn colorize_level(level: Level) -> &'static str {
    match level {
        Level::Error => "\x1b[1;31mERROR\x1b[0m",
        Level::Warn => "\x1b[1;33mWARN\x1b[0m",
        Level::Info => "\x1b[1;32mINFO\x1b[0m",
        Level::Debug => "\x1b[1;34mDEBUG\x1b[0m",
        Level::Trace => "\x1b[1;35mTRACE\x1b[0m",
    }
}
