use std::io::IsTerminal;
pub enum OutputEnvironment {
    Journal,
    Terminal,
    Plain,
}

impl OutputEnvironment {
    pub fn detect() -> Self {
        match () {
            _ if std::env::var("JOURNAL_STREAM").is_ok() => OutputEnvironment::Journal,
            _ if std::io::stderr().is_terminal() => OutputEnvironment::Terminal,
            _ => OutputEnvironment::Plain,
        }
    }
}
