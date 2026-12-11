use crate::assert_cli_snapshot;
use crate::support::Project;

#[test]
fn local_json_config() {
    let project = Project::sample().file(".todorc.json", r#"{"tags": ["HACK"], "format": "flat"}"#);
    assert_cli_snapshot!(project.run(&["scan"]));
}

#[test]
fn local_toml_config() {
    let project = Project::sample().file(".todorc.toml", "tags = [\"NOTE\"]\nformat = \"flat\"\n");
    assert_cli_snapshot!(project.run(&["scan"]));
}

#[test]
fn parent_config_is_found() {
    let project =
        Project::sample().file(".todorc.json", r#"{"tags": ["FIXME"], "format": "flat"}"#);
    let mut cmd = project.cmd();
    cmd.current_dir(project.join("src")).args(["scan", "."]);
    let output = cmd.output().unwrap();
    assert_cli_snapshot!(String::from_utf8_lossy(&output.stdout));
}

#[test]
fn global_config_is_fallback() {
    let project =
        Project::sample().global_config("config.toml", "tags = \"TODO\"\nformat = \"flat\"\n");
    assert_cli_snapshot!(project.run(&["scan"]));
}

#[test]
fn explicit_config_flag() {
    let project = Project::sample()
        .file(".todorc.json", r#"{"tags": ["FIXME"], "format": "flat"}"#)
        .file("other.json", r#"{"tags": ["NOTE"], "format": "flat"}"#);
    assert_cli_snapshot!(project.run(&["scan", "--config", "other.json"]));
}

#[test]
fn env_overrides_file() {
    let project =
        Project::sample().file(".todorc.json", r#"{"tags": ["FIXME"], "format": "tree"}"#);
    assert_cli_snapshot!(project.run_env(
        &["scan"],
        &[
            ("TODO_TREE_TAGS", "TODO,HACK"),
            ("TODO_TREE_FORMAT", "flat")
        ]
    ));
}

#[test]
fn args_override_env_and_file() {
    let project = Project::sample().file(".todorc.json", r#"{"tags": ["FIXME"]}"#);
    assert_cli_snapshot!(project.run_env(
        &["scan", "--tags", "NOTE", "--format", "flat"],
        &[("TODO_TREE_TAGS", "TODO")]
    ));
}

#[test]
fn exclude_lists_append_across_layers() {
    let project = Project::sample().file(
        ".todorc.json",
        r#"{"exclude": ["scripts/**"], "format": "flat"}"#,
    );
    assert_cli_snapshot!(project.run_env(
        &["scan", "--exclude", "src/lib.rs"],
        &[("TODO_TREE_EXCLUDE", "src/main.rs")]
    ));
}

#[test]
fn custom_pattern() {
    let project = Project::new()
        .file("a.txt", "TODO first\n  FIXME: second\n")
        .file(".todorc.json", r#"{"custom_pattern": "(^|\\s)($TAGS)(?:\\(([^)]+)\\))?:?\\s*(.*)$", "format": "flat"}"#);
    assert_cli_snapshot!(project.run(&["scan"]));
}

#[test]
fn init_creates_json_config() {
    let project = Project::new();
    let output = project.run(&["init"]);
    assert_cli_snapshot!(format!(
        "{output}=== .todorc.json\n{}",
        project.read(".todorc.json")
    ));
}

#[test]
fn init_creates_toml_config() {
    let project = Project::new();
    let output = project.run(&["init", "--format", "toml"]);
    assert_cli_snapshot!(format!(
        "{output}=== .todorc.toml\n{}",
        project.read(".todorc.toml")
    ));
}

#[test]
fn init_refuses_to_overwrite_without_force() {
    let project = Project::new().file(".todorc.json", "{}");
    assert_cli_snapshot!(project.run(&["init"]));
}

#[test]
fn init_force_overwrites() {
    let project = Project::new().file(".todorc.json", "{}");
    let output = project.run(&["init", "--force", "-q"]);
    assert_cli_snapshot!(format!(
        "{output}=== .todorc.json\n{}",
        project.read(".todorc.json")
    ));
}

#[test]
fn local_config_layers_over_global() {
    let project = Project::sample()
        .global_config(
            "config.toml",
            "format = \"flat\"\nexclude = [\"scripts/**\"]\n",
        )
        .file(
            ".todorc.json",
            r#"{"tags": ["TODO", "NOTE"], "exclude": ["src/main.rs"]}"#,
        );
    assert_cli_snapshot!(project.run(&["scan"]));
}
