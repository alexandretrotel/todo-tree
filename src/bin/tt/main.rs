#[path = "../../app/mod.rs"]
mod app;

#[path = "../../todo_tree/mod.rs"]
mod todo_tree;

fn main() {
    let result = app::run();
    if let Err(report) = &result {
        app::report_error(report);
    }
    std::process::exit(app::exit_code_for(&result));
}
