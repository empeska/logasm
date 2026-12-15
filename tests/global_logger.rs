use logasm::{init, Logger};

// Simulating a completely separate module in a user's app
mod auth_module {
    use logasm::{log};
    use logasm::{Priority};

    pub fn login_user(username: &str) {
        // Uses the global logger without having it passed in!
        log(Priority::Info, &format!("User '{username}' logged in"));
    }
}

#[test]
fn test_global_logger_across_modules() {
    let my_logger = Logger::new();

    // 2. Initialize the global slot
    assert!(init(my_logger).is_ok());

    // 3. Verify that calling init() a second time fails safely
    let second_logger = Logger::new();
    assert!(init(second_logger).is_err());

    // 4. Call a function in another module that uses the global logger
    auth_module::login_user("test_user");
}
