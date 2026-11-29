//! A compact Rust logging facade used to exercise Rust syntax highlighting.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Info,
    Warning,
    Error,
}

pub trait Sink {
    fn write(&mut self, level: Level, message: &str);
}

#[derive(Default)]
pub struct ConsoleSink {
    entries: Vec<String>,
}

impl Sink for ConsoleSink {
    fn write(&mut self, level: Level, message: &str) {
        let line = format!("[{level:?}] {message}");
        println!("{line}");
        self.entries.push(line);
    }
}

impl ConsoleSink {
    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

pub fn log<T: fmt::Display>(sink: &mut impl Sink, level: Level, value: T) {
    let message = value.to_string();
    sink.write(level, &message);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_messages() {
        let mut sink = ConsoleSink::default();
        log(&mut sink, Level::Info, "hello");
        assert_eq!(sink.len(), 1);
    }
}
