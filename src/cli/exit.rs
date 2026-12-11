use crate::domain::Report;
use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExitCode {
    Ok = 0,
    General = 1,
    Config = 3,
    Io = 4,
    FailOn = 5,
}

impl ExitCode {
    pub fn of(result: &Result<Outcome>) -> Self {
        match result {
            Ok(Outcome::Clean) => Self::Ok,
            Ok(Outcome::FailOn { .. }) => Self::FailOn,
            Err(error) => for_error(error),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Clean,
    FailOn { count: usize, tags: Vec<String> },
}

impl Outcome {
    pub fn fail_on(report: &Report, tags: Option<&[String]>) -> Self {
        let Some(tags) = tags else {
            return Self::Clean;
        };
        let count = report
            .items()
            .filter(|(_, item)| tags.iter().any(|tag| tag.eq_ignore_ascii_case(&item.tag)))
            .count();
        if count == 0 {
            return Self::Clean;
        }
        Self::FailOn {
            count,
            tags: tags.to_vec(),
        }
    }

    pub fn message(&self) -> Option<String> {
        let Self::FailOn { count, tags } = self else {
            return None;
        };
        Some(format!(
            "found {count} {} matching --fail-on {}",
            if *count == 1 { "item" } else { "items" },
            tags.join(",")
        ))
    }
}

fn for_error(error: &Error) -> ExitCode {
    match error {
        Error::Config { .. } | Error::Env(_) | Error::CustomRegex { .. } => ExitCode::Config,
        Error::Read { .. }
        | Error::Write { .. }
        | Error::ResolvePath { .. }
        | Error::CurrentDir(_)
        | Error::Output(_)
        | Error::Prompt(_) => ExitCode::Io,
        Error::Usage(_)
        | Error::SerializeConfig(_)
        | Error::Baseline { .. }
        | Error::Glob { .. }
        | Error::GlobMatcher(_)
        | Error::GitUnavailable(_)
        | Error::GitCommand { .. }
        | Error::GitRepoNotFound { .. }
        | Error::GitMergeBaseNotFound { .. }
        | Error::WatchStart(_)
        | Error::Watch { .. } => ExitCode::General,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::item;
    use std::path::PathBuf;

    fn report() -> Report {
        let mut report = Report::default();
        report.add_file(
            PathBuf::from("a.rs"),
            vec![item("TODO", 1), item("FIXME", 2)],
        );
        report
    }

    #[test]
    fn fail_on_counts_matching_tags_case_insensitively() {
        let tags = vec!["fixme".to_string()];
        let outcome = Outcome::fail_on(&report(), Some(&tags));
        assert_eq!(
            outcome,
            Outcome::FailOn {
                count: 1,
                tags: tags.clone()
            }
        );
        assert_eq!(ExitCode::of(&Ok(outcome)), ExitCode::FailOn);
    }

    #[test]
    fn fail_on_without_matches_is_clean() {
        let tags = vec!["BUG".to_string()];
        assert_eq!(Outcome::fail_on(&report(), Some(&tags)), Outcome::Clean);
        assert_eq!(Outcome::fail_on(&report(), None), Outcome::Clean);
    }

    #[test]
    fn fail_on_message_pluralizes() {
        let one = Outcome::FailOn {
            count: 1,
            tags: vec!["FIXME".to_string()],
        };
        let two = Outcome::FailOn {
            count: 2,
            tags: vec!["FIXME".to_string(), "BUG".to_string()],
        };
        assert_eq!(
            one.message().unwrap(),
            "found 1 item matching --fail-on FIXME"
        );
        assert_eq!(
            two.message().unwrap(),
            "found 2 items matching --fail-on FIXME,BUG"
        );
        assert!(Outcome::Clean.message().is_none());
    }

    #[test]
    fn clean_outcome_exits_zero() {
        assert_eq!(ExitCode::of(&Ok(Outcome::Clean)), ExitCode::Ok);
    }

    #[test]
    fn io_errors_exit_with_io_code() {
        let error = Error::Output(std::io::Error::other("boom"));
        assert_eq!(ExitCode::of(&Err(error)), ExitCode::Io);
    }

    #[test]
    fn config_errors_exit_with_config_code() {
        let error = Error::Config {
            path: ".todorc".into(),
            source: Box::new(figment::Error::from("bad value".to_string())),
        };
        assert_eq!(ExitCode::of(&Err(error)), ExitCode::Config);
    }

    #[test]
    fn usage_errors_exit_with_general_code() {
        let error = Error::Usage("something went wrong".to_string());
        assert_eq!(ExitCode::of(&Err(error)), ExitCode::General);
    }
}
