use crate::domain::Report;
use crate::error::{Error, Result};
use crate::render::plural;

pub fn fail_on(report: &Report, tags: Option<&[String]>) -> Result<()> {
    let Some(tags) = tags else {
        return Ok(());
    };
    let count = report
        .items()
        .filter(|(_, item)| tags.iter().any(|tag| tag.eq_ignore_ascii_case(&item.tag)))
        .count();
    if count == 0 {
        return Ok(());
    }
    Err(Error::FailOn(format!(
        "found {} matching --fail-on {}",
        plural(count, "item"),
        tags.join(",")
    )))
}

pub fn exit_code(result: &Result<()>) -> i32 {
    match result {
        Ok(()) => 0,
        Err(Error::FailOn(_)) => 1,
        Err(_) => 2,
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

    fn message(tags: &[&str]) -> Option<String> {
        let tags: Vec<String> = tags.iter().map(ToString::to_string).collect();
        fail_on(&report(), Some(&tags)).err().map(|e| e.to_string())
    }

    #[test]
    fn fail_on_counts_matching_tags_case_insensitively() {
        assert_eq!(
            message(&["todo"]).as_deref(),
            Some("found 1 item matching --fail-on todo")
        );
        let tags = ["todo".to_string()];
        assert_eq!(exit_code(&fail_on(&report(), Some(&tags))), 1);
    }

    #[test]
    fn fail_on_message_pluralizes_and_joins_tags() {
        assert_eq!(
            message(&["FIXME", "BUG"]).as_deref(),
            Some("found 2 items matching --fail-on FIXME,BUG")
        );
    }

    #[test]
    fn fail_on_without_matches_is_ok() {
        assert_eq!(message(&["BUG"]), None);
        assert!(fail_on(&report(), None).is_ok());
    }

    #[test]
    fn ok_exits_zero() {
        assert_eq!(exit_code(&Ok(())), 0);
    }

    #[test]
    fn errors_exit_two() {
        let error = Error::Usage("something went wrong".to_string());
        assert_eq!(exit_code(&Err(error)), 2);
    }
}
