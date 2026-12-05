#[path = "../todo-tree/app/mod.rs"]
mod app;

fn main() {
    let result = app::run();
    if let Err(report) = &result {
        app::report_error(report);
    }
    std::process::exit(app::exit_code_for(&result));
}
