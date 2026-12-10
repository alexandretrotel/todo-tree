use assert_cmd::Command;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

pub fn filters() -> Vec<(String, String)> {
    vec![
        (
            r"(scanned in |Scan time:\s+)\d+(\.\d+)?m?s".into(),
            "$1[duration]".into(),
        ),
        (
            r#""duration_ms": \d+"#.into(),
            r#""duration_ms": [duration]"#.into(),
        ),
        (
            format!(
                r#""version": "{}""#,
                regex_escape(env!("CARGO_PKG_VERSION"))
            ),
            r#""version": "[version]""#.into(),
        ),
        (r"\d+(d|mo|y) ago|today".into(), "[age]".into()),
    ]
}

#[macro_export]
macro_rules! assert_cli_snapshot {
    ($output:expr) => {
        insta::with_settings!({ filters => $crate::support::filters().iter().map(|(a, b)| (a.as_str(), b.as_str())).collect::<Vec<_>>() }, {
            insta::assert_snapshot!($output);
        });
    };
}

pub struct Project {
    dir: TempDir,
    xdg: TempDir,
}

impl Project {
    pub fn new() -> Self {
        Self {
            dir: TempDir::new().unwrap(),
            xdg: TempDir::new().unwrap(),
        }
    }

    pub fn sample() -> Self {
        Self::new()
            .file(
                "src/main.rs",
                "fn main() {}\n// TODO: wire up args\n// FIXME(ana): crash on empty input\n",
            )
            .file(
                "src/lib.rs",
                "// HACK: temporary workaround\npub fn f() {}\n// NOTE: keep in sync with docs\n",
            )
            .file("scripts/build.py", "# TODO: cache downloads\nprint('hi')\n")
            .file("README.md", "No tags here.\n")
    }

    pub fn file(self, path: &str, content: &str) -> Self {
        let path = self.dir.path().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
        self
    }

    pub fn global_config(self, name: &str, content: &str) -> Self {
        let dir = self.xdg.path().join("todo-tree");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(name), content).unwrap();
        self
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    pub fn join(&self, path: &str) -> PathBuf {
        self.dir.path().join(path)
    }

    pub fn read(&self, path: &str) -> String {
        fs::read_to_string(self.join(path)).unwrap()
    }

    pub fn git(&self, args: &[&str]) {
        let status = std::process::Command::new("git")
            .current_dir(self.path())
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Ana")
            .env("GIT_AUTHOR_EMAIL", "ana@example.com")
            .env("GIT_COMMITTER_NAME", "Ana")
            .env("GIT_COMMITTER_EMAIL", "ana@example.com")
            .env("GIT_AUTHOR_DATE", "2024-01-01T00:00:00Z")
            .env("GIT_COMMITTER_DATE", "2024-01-01T00:00:00Z")
            .output()
            .unwrap()
            .status;
        assert!(status.success(), "git {args:?} failed");
    }

    pub fn commit_all(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-qm", message]);
    }

    pub fn init_repo(&self) {
        self.git(&["init", "-q", "-b", "main"]);
        self.commit_all("init");
    }

    pub fn cmd(&self) -> Command {
        let mut cmd = Command::cargo_bin("tt").unwrap();
        cmd.current_dir(self.path())
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.xdg.path())
            .env("XDG_CONFIG_HOME", self.xdg.path())
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("NO_COLOR", "1")
            .env("CI", "1");
        cmd
    }

    pub fn run(&self, args: &[&str]) -> String {
        self.render(self.cmd().args(args))
    }

    pub fn run_env(&self, args: &[&str], env: &[(&str, &str)]) -> String {
        let mut cmd = self.cmd();
        cmd.envs(env.iter().copied());
        self.render(cmd.args(args))
    }

    pub fn render(&self, cmd: &mut Command) -> String {
        let output = cmd.output().unwrap();
        let text = format!(
            "exit: {}\n--- stdout\n{}--- stderr\n{}",
            output.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr),
        );
        let canonical = self.path().canonicalize().unwrap();
        text.replace(&canonical.display().to_string(), "[ROOT]")
            .replace(&self.path().display().to_string(), "[ROOT]")
    }
}

fn regex_escape(text: &str) -> String {
    text.replace('.', r"\.")
}
