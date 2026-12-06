use super::fail_on::FailOnMatched;
use crate::error::Error;
use anyhow::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitCode {
    Ok = 0,
    General = 1,
    Config = 3,
    Io = 4,
    FailOn = 5,
}

impl ExitCode {
    pub fn for_result(result: &Result<()>) -> Self {
        let Err(report) = result else {
            return Self::Ok;
        };

        if report.downcast_ref::<FailOnMatched>().is_some() {
            return Self::FailOn;
        }

        for cause in report.chain() {
            match cause.downcast_ref::<Error>() {
                Some(Error::Config { .. } | Error::Env(_) | Error::CustomPattern { .. }) => {
                    return Self::Config;
                }
                Some(Error::Read { .. } | Error::Write { .. }) => return Self::Io,
                _ => {}
            }
        }

        if report
            .chain()
            .any(|cause| cause.downcast_ref::<std::io::Error>().is_some())
        {
            return Self::Io;
        }

        Self::General
    }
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
        assert_eq!(ExitCode::for_result(&result), ExitCode::FailOn);
    }

    #[test]
    fn ok_result_exits_zero() {
        assert_eq!(ExitCode::for_result(&Ok(())), ExitCode::Ok);
    }

    #[test]
    fn io_error_exits_with_io_code() {
        let err = std::io::Error::other("boom");
        let result: Result<()> = Err(Report::new(err));
        assert_eq!(ExitCode::for_result(&result), ExitCode::Io);
    }

    #[test]
    fn config_parse_error_exits_with_config_code() {
        let err = Error::Config {
            path: ".todorc".into(),
            source: Box::new(figment::Error::from("bad value".to_string())),
        };
        let result: Result<()> = Err(Report::new(err).context("Failed to load config"));
        assert_eq!(ExitCode::for_result(&result), ExitCode::Config);
    }

    #[test]
    fn invalid_custom_pattern_exits_with_config_code() {
        let pattern = String::from("(");
        let source = regex::Regex::new(&pattern).unwrap_err();
        let err = Error::CustomPattern {
            pattern,
            source: Box::new(source),
        };
        let result: Result<()> = Err(Report::new(err));
        assert_eq!(ExitCode::for_result(&result), ExitCode::Config);
    }

    #[test]
    fn unrecognized_error_exits_with_general_code() {
        let result: Result<()> = Err(anyhow!("something went wrong"));
        assert_eq!(ExitCode::for_result(&result), ExitCode::General);
    }
}
