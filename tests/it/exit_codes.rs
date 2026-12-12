use crate::assert_cli_snapshot;
use crate::support::Project;

#[test]
fn fail_on_match_exits_1() {
    assert_cli_snapshot!(Project::sample().run(&["scan", "-q", "--fail-on", "fixme,bug"]));
}

#[test]
fn fail_on_without_match_exits_0() {
    assert_cli_snapshot!(Project::sample().run(&["scan", "-q", "--fail-on", "BUG"]));
}

#[test]
fn stats_fail_on_exits_1() {
    assert_cli_snapshot!(Project::sample().run(&["stats", "-q", "--fail-on", "HACK"]));
}

#[test]
fn missing_path_exits_2() {
    assert_cli_snapshot!(Project::new().run(&["scan", "does-not-exist"]));
}

#[test]
fn invalid_config_exits_2() {
    assert_cli_snapshot!(
        Project::sample()
            .file(".todorc.json", "{ nope")
            .run(&["scan"])
    );
}

#[test]
fn unknown_config_key_exits_2() {
    assert_cli_snapshot!(
        Project::sample()
            .file(".todorc.json", r#"{"tagz": []}"#)
            .run(&["scan"])
    );
}

#[test]
fn invalid_custom_pattern_exits_2() {
    assert_cli_snapshot!(
        Project::sample()
            .file(".todorc.json", r#"{"custom_pattern": "("}"#)
            .run(&["scan"])
    );
}

#[test]
fn invalid_glob_exits_2() {
    assert_cli_snapshot!(Project::sample().run(&["scan", "--include", "a[", "-q"]));
}

#[test]
fn group_by_tag_with_json_exits_2() {
    assert_cli_snapshot!(Project::sample().run(&["scan", "--group-by", "tag", "--format", "json"]));
}

#[test]
fn since_outside_repo_exits_2() {
    assert_cli_snapshot!(Project::sample().run(&["scan", "--since", "main"]));
}

#[test]
fn usage_error_exits_2() {
    assert_cli_snapshot!(Project::new().run(&["scan", "--nope"]));
}
