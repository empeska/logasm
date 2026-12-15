use std::sync::OnceLock;
mod output;
mod outputenv;
pub mod priority;

use output::Output;
use outputenv::OutputEnvironment;
pub use priority::Priority;

use crate::logger::output::*;

pub struct Logger {
    output: Box<dyn Output>,
}

impl Logger {
    /// Creates a new logger with automatically detected output.
    pub fn new() -> Self {
        let output = Self::create_output(OutputEnvironment::detect());
        Self { output }
    }

    /// Logs a message with the specified priority.
    ///
    /// # Arguments
    ///
    /// * `priority` - Severity level of the message.
    /// * `msg` - Message to log.
    pub fn log(&self, priority: Priority, msg: &str) {
        self.output.log(priority, msg);
    }

    fn create_output(env: OutputEnvironment) -> Box<dyn Output> {
        match env {
            OutputEnvironment::Journal => Box::new(JournalOutput),
            OutputEnvironment::Terminal => Box::new(TerminalOutput),
            //OutputEnvironment::Plain => Box::new(PlainOutput),
            OutputEnvironment::Plain => Box::new(TerminalOutput), // TODO Zaimplementuj PlainOutput
                                                                  // jak będą kolory
        }
    }
}

impl Default for Logger {
    fn default() -> Self {
        Self::new()
    }
}

static LOGGER: OnceLock<Logger> = OnceLock::new();

pub fn init(logger: Logger) -> Result<(), Logger> {
    LOGGER.set(logger)
}

pub fn get() -> &'static Logger {
    LOGGER
        .get()
        .expect("Logger was not initialized! Call init() first.")
}
