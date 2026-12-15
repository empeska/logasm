# logasm
Light logging library for Rust with automatic environment detection and formatting.

## Features
- Environment detection
 - Systemd priority formatting
 - Terminal priority messages
- Stupid simple API
- No external dependencies

## Usage
```rust
use logasm::{Logger, Priority};

fn main() {
    let logger = Logger::new();

    // Local instance
    logger.log(Priority::Info, "Application started");
    logger.log(Priority::Warning, "Something unexpected happened");
    logger.log(Priority::Error, "An error occurred");

    // Global instance
    logasm::init(logger);
    logasm::log(Priority::Info, "Hello from anywhere!");
}
```
it really is that simple.

## Output environments
logasm automatically detects the output environment:
- Journal – uses systemd journal-compatible priority prefixes.
- Terminal – uses human-readable severity labels.
- Plain – currently uses the same formatting as terminal output.

## License
See [LICENSE](LICENSE).
