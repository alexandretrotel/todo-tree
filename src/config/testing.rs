pub static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn set_env(key: &str, value: Option<&std::ffi::OsStr>) {
    unsafe {
        match value {
            Some(value) => std::env::set_var(key, value),
            None => std::env::remove_var(key),
        }
    }
}
