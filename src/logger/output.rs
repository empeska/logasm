use super::priority::Priority;

pub trait Output: Send + Sync {
    fn format(&self, priority: Priority, msg: &str) -> String;
    fn log(&self, priority: Priority, msg: &str) {
        eprintln!("{}", self.format(priority, msg));
    }
}

#[derive(Default)]
pub struct JournalOutput;
#[derive(Default)]
pub struct TerminalOutput;

impl Output for JournalOutput {
    fn format(&self, priority: Priority, msg: &str) -> String {
        let prefix = match priority {
            Priority::Emergency => "<0>",
            Priority::Alert => "<1>",
            Priority::Critical => "<2>",
            Priority::Error => "<3>",
            Priority::Warning => "<4>",
            Priority::Notice => "<5>",
            Priority::Info => "<6>",
            Priority::Debug => "<7>",
        };
        format!("{prefix}{msg}")
    }
}

impl Output for TerminalOutput {
    fn format(&self, priority: Priority, msg: &str) -> String {
        let prefix = match priority {
            Priority::Emergency => "[EMERGENCY]",
            Priority::Alert => "[ALERT]",
            Priority::Critical => "[CRIT]",
            Priority::Error => "[ERROR]",
            Priority::Warning => "[WARN]",
            Priority::Notice => "[NOTICE]",
            Priority::Info => "[INFO]",
            Priority::Debug => "[DEBUG]",
        };
        format!("{prefix} {msg}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journal_formats_all_priorities() {
        let output = JournalOutput;
        let msg = "test message";
        let cases = [
            (Priority::Emergency, "<0>test message"),
            (Priority::Alert, "<1>test message"),
            (Priority::Critical, "<2>test message"),
            (Priority::Error, "<3>test message"),
            (Priority::Warning, "<4>test message"),
            (Priority::Notice, "<5>test message"),
            (Priority::Info, "<6>test message"),
            (Priority::Debug, "<7>test message"),
        ];
        for (priority, expected) in cases {
            assert_eq!(output.format(priority, msg), expected);
        }
    }
    #[test]
    fn terminal_formats_all_priorities() {
        let output = TerminalOutput;
        let msg = "test message";
        let cases = [
            (Priority::Emergency, "[EMERGENCY] test message"),
            (Priority::Alert, "[ALERT] test message"),
            (Priority::Critical, "[CRIT] test message"),
            (Priority::Error, "[ERROR] test message"),
            (Priority::Warning, "[WARN] test message"),
            (Priority::Notice, "[NOTICE] test message"),
            (Priority::Info, "[INFO] test message"),
            (Priority::Debug, "[DEBUG] test message"),
        ];
        for (priority, expected) in cases {
            assert_eq!(output.format(priority, msg), expected);
        }
    }
}
