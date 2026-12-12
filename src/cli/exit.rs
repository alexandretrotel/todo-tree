use crate::domain::Report;
use crate::error::{Error, Result};
use crate::render::plural;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Clean,
    FailOn(String),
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
        Self::FailOn(format!(
            "found {} matching --fail-on {}",
            plural(count, "item"),
            tags.join(",")
        ))
    }
}

pub fn exit_code(result: &Result<Outcome>) -> i32 {
    match result {
        Ok(Outcome::Clean) => 0,
        Ok(Outcome::FailOn(_)) => 5,
        Err(Error::Config { .. } | Error::CustomRegex { .. }) => 3,
        Err(
            Error::Read { .. }
            | Error::Write { .. }
            | Error::ResolvePath { .. }
            | Error::CurrentDir(_)
            | Error::Output(_)
            | Error::Prompt(_),
        ) => 4,
        Err(_) => 1,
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
            vec![item("TODO", 1), item("FIXME", 2), item("FIXME", 3)],
        );
        report
    }

    fn fail_on(tags: &[&str]) -> Outcome {
        let tags: Vec<String> = tags.iter().map(ToString::to_string).collect();
        Outcome::fail_on(&report(), Some(&tags))
    }

    #[test]
    fn fail_on_counts_matching_tags_case_insensitively() {
        let outcome = fail_on(&["todo"]);
        assert_eq!(
            outcome,
            Outcome::FailOn("found 1 item matching --fail-on todo".to_string())
        );
        assert_eq!(exit_code(&Ok(outcome)), 5);
    }

    #[test]
    fn fail_on_message_pluralizes_and_joins_tags() {
        assert_eq!(
            fail_on(&["FIXME", "BUG"]),
            Outcome::FailOn("found 2 items matching --fail-on FIXME,BUG".to_string())
        );
    }

    #[test]
    fn fail_on_without_matches_is_clean() {
        assert_eq!(fail_on(&["BUG"]), Outcome::Clean);
        assert_eq!(Outcome::fail_on(&report(), None), Outcome::Clean);
    }

    #[test]
    fn clean_outcome_exits_zero() {
        assert_eq!(exit_code(&Ok(Outcome::Clean)), 0);
    }

    #[test]
    fn io_errors_exit_with_io_code() {
        let error = Error::Output(std::io::Error::other("boom"));
        assert_eq!(exit_code(&Err(error)), 4);
    }

    #[test]
    fn config_errors_exit_with_config_code() {
        let error = Error::Config {
            path: ".todorc.json".into(),
            source: serde_json::from_str::<()>("{").unwrap_err(),
        };
        assert_eq!(exit_code(&Err(error)), 3);
    }

    #[test]
    fn usage_errors_exit_with_general_code() {
        let error = Error::Usage("something went wrong".to_string());
        assert_eq!(exit_code(&Err(error)), 1);
    }
}
