use std::env;

use super::CheckResult;

/// Check if an environment variable is set. The value never reaches the
/// result, since these variables often hold secrets and the output ends up in
/// CI logs.
pub fn check_env_var(var_name: &str) -> CheckResult {
    describe(var_name, env::var_os(var_name).map(|v| v.is_empty()))
}

/// Describe a variable from whether it is set, and if so whether it is empty
fn describe(var_name: &str, is_empty: Option<bool>) -> CheckResult {
    match is_empty {
        None => CheckResult::fail("Env", var_name, "not set"),
        Some(true) => CheckResult::pass("Env", var_name, "set (empty)"),
        Some(false) => CheckResult::pass("Env", var_name, "set"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_existing_env() {
        // PATH should exist on any system
        let result = check_env_var("PATH");
        assert!(result.passed);
    }

    #[test]
    fn test_check_missing_env() {
        let result = check_env_var("DEFINITELY_NOT_A_REAL_ENV_VAR_12345");
        assert!(!result.passed);
    }

    #[test]
    fn test_value_is_never_shown() {
        // PATH is long enough that the old output showed the start of it
        assert_eq!(check_env_var("PATH").message, "set");
    }

    #[test]
    fn test_describe() {
        let missing = describe("API_KEY", None);
        assert!(!missing.passed);
        assert_eq!(missing.message, "not set");

        let empty = describe("API_KEY", Some(true));
        assert!(empty.passed);
        assert_eq!(empty.message, "set (empty)");
    }
}
