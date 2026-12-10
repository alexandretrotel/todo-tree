use crate::assert_cli_snapshot;
use crate::support::Project;

#[test]
fn tags_filter() {
    assert_cli_snapshot!(Project::sample().run(&[
        "scan",
        "--format",
        "flat",
        "--tags",
        "todo,hack"
    ]));
}

#[test]
fn tag_typo_suggestion() {
    assert_cli_snapshot!(Project::sample().run(&["scan", "--format", "flat", "--tags", "fixm"]));
}

#[test]
fn include_and_exclude() {
    let project = Project::sample();
    assert_cli_snapshot!(project.run(&[
        "scan",
        "--format",
        "flat",
        "--include",
        "*.rs",
        "--exclude",
        "src/lib.rs"
    ]));
}

#[test]
fn depth() {
    assert_cli_snapshot!(
        Project::sample()
            .file("top.rs", "// TODO: top\n")
            .run(&["scan", "--format", "flat", "--depth", "1"])
    );
}

#[test]
fn hidden_files() {
    let project = Project::sample().file(".hidden/x.rs", "// TODO: hidden\n");
    let default = project.run(&["scan", "--format", "flat", "--tags", "TODO"]);
    let hidden = project.run(&["scan", "--format", "flat", "--tags", "TODO", "--hidden"]);
    assert_cli_snapshot!(format!("{default}=== --hidden\n{hidden}"));
}

#[test]
fn gitignore_is_respected() {
    let project = Project::sample().file(".gitignore", "scripts/\n");
    project.git(&["init", "-q"]);
    assert_cli_snapshot!(project.run(&["scan", "--format", "flat"]));
}

#[test]
fn ignore_case() {
    let project = Project::new().file("a.rs", "// todo: lower\n// TODO: upper\n");
    let strict = project.run(&["scan", "--format", "flat"]);
    let loose = project.run(&["scan", "--format", "flat", "--ignore-case"]);
    assert_cli_snapshot!(format!("{strict}=== --ignore-case\n{loose}"));
}

#[test]
fn no_require_colon() {
    let project = Project::new().file(
        "a.rs",
        "// TODO without colon\n// TODO\n// TODO: with colon\n",
    );
    let strict = project.run(&["scan", "--format", "flat"]);
    let loose = project.run(&["scan", "--format", "flat", "--no-require-colon"]);
    assert_cli_snapshot!(format!("{strict}=== --no-require-colon\n{loose}"));
}

#[test]
fn comment_styles() {
    let project = Project::new().file(
        "mixed.txt",
        "// TODO: slash\n# TODO: hash\n<!-- TODO: html -->\n; TODO: semi\n/* TODO: block */\n * TODO: star\n-- TODO: sql\n% TODO: tex\nREM TODO: bat\n:: TODO: cmd\nlet x = \"TODO: in string\";\n",
    );
    assert_cli_snapshot!(project.run(&["scan", "--format", "flat"]));
}
