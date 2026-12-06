use super::fail_on::FailOnMatched;
use anyhow::Result;

pub const OK: i32 = 0;
pub const GENERAL: i32 = 1;
pub const CONFIG: i32 = 3;
pub const IO: i32 = 4;
pub const FAIL_ON: i32 = 5;

pub fn exit_code_for(result: &Result<()>) -> i32 {
    let Err(report) = result else {
        return OK;
    };

    if report.downcast_ref::<FailOnMatched>().is_some() {
        return FAIL_ON;
    }

    for cause in report.chain() {
        match cause.downcast_ref::<crate::error::Error>() {
            Some(
                crate::error::Error::Config { .. }
                | crate::error::Error::Env(_)
                | crate::error::Error::CustomPattern { .. },
            ) => {
                return CONFIG;
            }
            Some(crate::error::Error::Read { .. } | crate::error::Error::Write { .. }) => {
                return IO;
            }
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
        let err = crate::error::Error::Config {
            path: ".todorc".into(),
            source: Box::new(figment::Error::from("bad value".to_string())),
        };
        let result: Result<()> = Err(Report::new(err).context("Failed to load config"));
        assert_eq!(exit_code_for(&result), CONFIG);
    }

    #[test]
    fn invalid_custom_pattern_exits_with_config_code() {
        let pattern = String::from("(");
        let source = regex::Regex::new(&pattern).unwrap_err();
        let err = crate::error::Error::CustomPattern {
            pattern,
            source: Box::new(source),
        };
        let result: Result<()> = Err(Report::new(err));
        assert_eq!(exit_code_for(&result), CONFIG);
    }

    #[test]
    fn unrecognized_error_exits_with_general_code() {
        let result: Result<()> = Err(anyhow!("something went wrong"));
        assert_eq!(exit_code_for(&result), GENERAL);
    }
}
