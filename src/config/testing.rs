use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn set_env(key: &str, value: Option<&std::ffi::OsStr>) {
    unsafe {
        match value {
            Some(value) => std::env::set_var(key, value),
            None => std::env::remove_var(key),
        }
    }
}

pub fn temp_path(name: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("todo_tree_config_test_{name}_{unique}"))
}
