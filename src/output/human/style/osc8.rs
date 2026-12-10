use crate::output::PrintOptions;
use std::path::Path;

pub fn osc8_link(path: &Path, line: usize, label: &str, options: &PrintOptions) -> Option<String> {
    if !options.human.clickable_links || !stdout_supports_osc8() {
        return None;
    }
    let abs_path = path.canonicalize().ok()?;
    Some(format!(
        "\x1b]8;;file://{}:{}\x1b\\{}\x1b]8;;\x1b\\",
        abs_path.display(),
        line,
        label
    ))
}

fn stdout_supports_osc8() -> bool {
    supports_hyperlinks::on(supports_hyperlinks::Stream::Stdout)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::output::HumanOptions;

    pub static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    pub struct ForceHyperlinkGuard(Option<std::ffi::OsString>);

    impl ForceHyperlinkGuard {
        pub fn set(value: &str) -> Self {
            let saved = std::env::var_os("FORCE_HYPERLINK");
            unsafe {
                std::env::set_var("FORCE_HYPERLINK", value);
            }
            Self(saved)
        }
    }

    impl Drop for ForceHyperlinkGuard {
        fn drop(&mut self) {
            unsafe {
                match &self.0 {
                    Some(v) => std::env::set_var("FORCE_HYPERLINK", v),
                    None => std::env::remove_var("FORCE_HYPERLINK"),
                }
            }
        }
    }

    fn options() -> PrintOptions {
        PrintOptions::default()
    }

    #[test]
    fn osc8_link_none_when_disabled() {
        let opts = PrintOptions {
            human: HumanOptions {
                clickable_links: false,
                ..HumanOptions::default()
            },
            ..options()
        };
        assert!(osc8_link(Path::new("Cargo.toml"), 1, "x", &opts).is_none());
    }

    #[test]
    fn stdout_supports_osc8_false_when_forced_off() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("0");

        assert!(!stdout_supports_osc8());
    }

    #[test]
    fn stdout_supports_osc8_true_when_forced_on() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("1");

        assert!(stdout_supports_osc8());
    }

    #[test]
    fn osc8_link_none_when_terminal_unsupported() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("0");

        assert!(osc8_link(Path::new("Cargo.toml"), 1, "x", &options()).is_none());
    }

    #[test]
    fn osc8_link_none_when_path_does_not_exist() {
        let _lock = ENV_LOCK.lock().unwrap();
        let _guard = ForceHyperlinkGuard::set("1");

        let missing = Path::new("/definitely/not/a/real/path/hopefully.rs");
        assert!(osc8_link(missing, 1, "x", &options()).is_none());
    }
}
