use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

static XDG_ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

pub fn set_env(key: &str, value: Option<&std::ffi::OsStr>) {
    unsafe {
        match value {
            Some(value) => std::env::set_var(key, value),
            None => std::env::remove_var(key),
        }
    }
}

pub fn with_xdg<T>(value: Option<&Path>, f: impl FnOnce() -> T) -> T {
    let _lock = XDG_ENV_LOCK.lock().unwrap();
    let previous = std::env::var_os("XDG_CONFIG_HOME");
    set_env("XDG_CONFIG_HOME", value.map(Path::as_os_str));
    let result = f();
    set_env("XDG_CONFIG_HOME", previous.as_deref());
    result
}

pub fn temp_path(name: &str) -> PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir().join(format!("todo_tree_config_test_{name}_{unique}"))
}
