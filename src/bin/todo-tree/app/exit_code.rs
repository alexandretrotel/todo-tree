//! Maps a top-level command [`Result`] to a process exit code, so scripts
//! can distinguish failure modes without parsing stderr (clap itself already
//! exits with code 2 on argument-parsing errors, before `run()` is called).

use super::commands::FailOnMatched;
use anyhow::Result;

/// Success.
pub const OK: i32 = 0;
/// An unclassified application error.
pub const GENERAL: i32 = 1;
/// The `.todorc` config file exists but couldn't be parsed.
pub const CONFIG: i32 = 3;
/// A filesystem operation (resolving a path, reading/writing a file,
/// watching a directory) failed.
pub const IO: i32 = 4;
/// `--fail-on` matched at least one item.
pub const FAIL_ON: i32 = 5;

/// Picks an exit code for `result` from the library's typed errors (or a
/// plain I/O error) in its chain, falling back to [`GENERAL`].
pub fn exit_code_for(result: &Result<()>) -> i32 {
    let Err(report) = result else {
        return OK;
    };

    if report.downcast_ref::<FailOnMatched>().is_some() {
        return FAIL_ON;
    }

    for cause in report.chain() {
        match cause.downcast_ref::<todo_tree::Error>() {
            Some(todo_tree::Error::Config { .. } | todo_tree::Error::Env(_)) => return CONFIG,
            Some(todo_tree::Error::Read { .. } | todo_tree::Error::Write { .. }) => return IO,
            _ => {}
        }
    }

    if report
        .chain()
        .any(|cause| cause.downcast_ref::<std::io::Error>().is_some())
    {
        return IO;
    }

    GENERAL
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::{Error as Report, anyhow};

    #[test]
    fn fail_on_match_exits_with_fail_on_code() {
        let err = FailOnMatched {
            count: 2,
            tags: vec!["FIXME".into()],
        };
        let result: Result<()> = Err(Report::new(err));
        assert_eq!(exit_code_for(&result), FAIL_ON);
    }

    #[test]
    fn ok_result_exits_zero() {
        assert_eq!(exit_code_for(&Ok(())), OK);
    }

    #[test]
    fn io_error_exits_with_io_code() {
        let err = std::io::Error::other("boom");
        let result: Result<()> = Err(Report::new(err));
        assert_eq!(exit_code_for(&result), IO);
    }

    #[test]
    fn config_parse_error_exits_with_config_code() {
        let err = todo_tree::Error::Config {
            path: ".todorc".into(),
            source: Box::new(figment::Error::from("bad value".to_string())),
        };
        let result: Result<()> = Err(Report::new(err).context("Failed to load config"));
        assert_eq!(exit_code_for(&result), CONFIG);
    }

    #[test]
    fn unrecognized_error_exits_with_general_code() {
        let result: Result<()> = Err(anyhow!("something went wrong"));
        assert_eq!(exit_code_for(&result), GENERAL);
    }
}
