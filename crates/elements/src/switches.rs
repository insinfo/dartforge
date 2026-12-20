//! Environment switches read on hot paths.

/// The value of the environment variable `$name` (`Option<&'static str>`),
/// read once per process at each place that asks. `getenv` walks the whole
/// environment under a global lock, so asking again for every expression of a
/// program cost more than what the switch decides, and would serialize the
/// threads that emit in parallel.
#[macro_export]
macro_rules! env_switch {
    ($name:literal) => {{
        static VALUE: std::sync::OnceLock<Option<String>> = std::sync::OnceLock::new();
        VALUE.get_or_init(|| std::env::var($name).ok()).as_deref()
    }};
}

#[cfg(test)]
mod tests {
    #[test]
    fn absent_switch_is_none_and_present_one_is_its_value() {
        assert_eq!(crate::env_switch!("DARTFORGE_NO_SUCH_SWITCH"), None);
        assert_eq!(
            crate::env_switch!("PATH").map(str::to_string),
            std::env::var("PATH").ok()
        );
    }
}
