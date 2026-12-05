use clap::{Args, Parser, Subcommand, ValueHint};
use clap_complete::Shell;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "todo-tree",
    author,
    version,
    about = "A CLI tool to find and display TODO-style comments in your codebase",
    long_about = "A CLI tool to find and display TODO-style comments in your codebase\n\
\n\
\x1b[1m\x1b[4mExamples:\x1b[0m\n\
  tt                              Scan the current directory\n\
  tt scan ./src --tags TODO,FIXME Scan for specific tags only\n\
  tt watch --json > todos.jsonl   Re-scan on save, streaming JSON\n\
  tt list --filter BUG            List only BUG items, flat\n\
  tt stats --plain                Summary counts, no color"
)]
pub struct Cli {
    #[command(flatten)]
    pub global: GlobalOptions,

    #[command(subcommand)]
    pub command: Option<Command>,
}

const GLOBAL: &str = "Global options";

#[derive(Args, Debug, Clone)]
pub struct GlobalOptions {
    #[arg(
        long,
        global = true,
        help_heading = GLOBAL,
        help = "Disable colored output (also set by a non-empty NO_COLOR)"
    )]
    pub no_color: bool,

    #[arg(
        short,
        long,
        global = true,
        help_heading = GLOBAL,
        conflicts_with = "quiet",
        help = "Show detailed errors, including source locations"
    )]
    pub verbose: bool,

    #[arg(
        short,
        long,
        global = true,
        help_heading = GLOBAL,
        help = "Only print results: no summary, progress, or status messages"
    )]
    pub quiet: bool,

    #[arg(
        long,
        global = true,
        help_heading = GLOBAL,
        value_hint = ValueHint::FilePath,
        help = "Path to config file"
    )]
    pub config: Option<PathBuf>,

    #[arg(
        long,
        global = true,
        help_heading = GLOBAL,
        help = "Never prompt interactively; fail instead of asking for confirmation"
    )]
    pub no_input: bool,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Command {
    #[command(visible_alias = "s", about = "Scan files and print TODO matches")]
    Scan(ScanCommand),
    #[command(visible_alias = "w", about = "Watch for file changes and re-scan")]
    Watch(WatchArgs),
    #[command(visible_alias = "l", visible_alias = "ls", about = "List TODO matches")]
    List(ListArgs),
    #[command(visible_alias = "t", about = "Manage configured TODO tags")]
    Tags(TagsArgs),
    #[command(about = "Create a default configuration file")]
    Init(InitArgs),
    #[command(about = "Show summary stats for TODO matches")]
    Stats(StatsArgs),
    #[command(about = "Generate a shell completion script")]
    Completions(CompletionsArgs),
    #[command(about = "Generate a man page")]
    Man,
}

#[derive(Args, Debug, Clone)]
pub struct CompletionsArgs {
    #[arg(help = "Shell to generate completions for")]
    pub shell: Shell,
}

#[derive(Args, Debug, Clone)]
pub struct ScanArgs {
    #[arg(value_hint = ValueHint::AnyPath, help = "Path to scan (defaults to current directory)")]
    pub path: Option<PathBuf>,
    #[arg(
        short,
        long,
        value_delimiter = ',',
        help = "Tags to search for (comma-separated)"
    )]
    pub tags: Option<Vec<String>>,
    #[arg(
        short,
        long,
        value_delimiter = ',',
        help = "File patterns to include (glob patterns, comma-separated)"
    )]
    pub include: Option<Vec<String>>,
    #[arg(
        short,
        long,
        value_delimiter = ',',
        help = "File patterns to exclude (glob patterns, comma-separated)"
    )]
    pub exclude: Option<Vec<String>>,
    #[arg(long, help = "Output results in JSON format (same as --format json)")]
    pub json: bool,
    #[arg(
        long,
        help = "Print flat output without grouping by file (same as --format flat)"
    )]
    pub flat: bool,
    #[arg(
        long,
        help = "Plain output: no color, no symbols, no hyperlinks (implies --flat unless --json is set)"
    )]
    pub plain: bool,
    #[arg(
        long,
        value_enum,
        conflicts_with_all = ["json", "flat"],
        help = "Output format [default: tree, or json when CI is set]"
    )]
    pub format: Option<FormatArg>,
    #[arg(
        long,
        value_name = "REF",
        help = "Only report TODOs on lines added since REF, e.g. main (includes uncommitted changes)"
    )]
    pub since: Option<String>,
    #[arg(
        long,
        help = "Show who last changed each TODO line and when (git blame)"
    )]
    pub blame: bool,
    #[arg(
        long,
        value_name = "FILE",
        value_hint = ValueHint::FilePath,
        help = "Hide TODOs already recorded in FILE, a saved `scan --json` output"
    )]
    pub baseline: Option<PathBuf>,
    #[arg(
        short,
        long,
        help = "Maximum directory depth to scan [default: unlimited]"
    )]
    pub depth: Option<usize>,
    #[arg(long, help = "Follow symlinks when scanning")]
    pub follow_links: bool,
    #[arg(long, help = "Include hidden files and directories")]
    pub hidden: bool,
    #[arg(long, help = "Ignore case when matching tags")]
    pub ignore_case: bool,
    #[arg(long, help = "Allow tags without a trailing colon")]
    pub no_require_colon: bool,
    #[arg(long, default_value = "file", help = "Sort order for results")]
    pub sort: SortOrder,
    #[arg(long, help = "Group output by tag")]
    pub group_by_tag: bool,
}

impl Default for ScanArgs {
    fn default() -> Self {
        Self {
            path: None,
            tags: None,
            include: None,
            exclude: None,
            json: false,
            flat: false,
            plain: false,
            format: None,
            since: None,
            blame: false,
            baseline: None,
            depth: None,
            follow_links: false,
            hidden: false,
            ignore_case: false,
            no_require_colon: false,
            sort: SortOrder::File,
            group_by_tag: false,
        }
    }
}

#[derive(Args, Debug, Clone, Default)]
pub struct ScanCommand {
    #[command(flatten)]
    pub scan: ScanArgs,
    #[arg(
        long,
        value_delimiter = ',',
        value_name = "TAGS",
        help = "Exit with code 5 if any of these tags are found (comma-separated)"
    )]
    pub fail_on: Option<Vec<String>>,
}

#[derive(Args, Debug, Clone)]
pub struct WatchArgs {
    #[command(flatten)]
    pub scan: ScanArgs,
    #[arg(
        long,
        default_value = "250",
        help = "Debounce window in milliseconds before re-scanning after a file change"
    )]
    pub debounce_ms: u64,
}

#[derive(Args, Debug, Clone, Default)]
pub struct ListArgs {
    #[arg(value_hint = ValueHint::AnyPath, help = "Path to scan (defaults to current directory)")]
    pub path: Option<PathBuf>,
    #[arg(
        short,
        long,
        value_delimiter = ',',
        help = "Tags to search for (comma-separated)"
    )]
    pub tags: Option<Vec<String>>,
    #[arg(
        short,
        long,
        value_delimiter = ',',
        help = "File patterns to include (glob patterns, comma-separated)"
    )]
    pub include: Option<Vec<String>>,
    #[arg(
        short,
        long,
        value_delimiter = ',',
        help = "File patterns to exclude (glob patterns, comma-separated)"
    )]
    pub exclude: Option<Vec<String>>,
    #[arg(long, help = "Output results in JSON format")]
    pub json: bool,
    #[arg(long, help = "Plain output: no color, no symbols, no hyperlinks")]
    pub plain: bool,
    #[arg(long, help = "Filter results by a specific tag")]
    pub filter: Option<String>,
    #[arg(
        long,
        value_delimiter = ',',
        value_name = "TAGS",
        help = "Exit with code 5 if any of these tags are found (comma-separated)"
    )]
    pub fail_on: Option<Vec<String>>,
    #[arg(long, help = "Ignore case when matching tags")]
    pub ignore_case: bool,
    #[arg(long, help = "Allow tags without a trailing colon")]
    pub no_require_colon: bool,
}

#[derive(Args, Debug, Clone)]
pub struct TagsArgs {
    #[arg(long, help = "Show tags in JSON format")]
    pub json: bool,
    #[arg(long, help = "Add a new tag to the configuration")]
    pub add: Option<String>,
    #[arg(long, help = "Remove a tag from the configuration")]
    pub remove: Option<String>,
    #[arg(long, help = "Reset tags to defaults")]
    pub reset: bool,
}

#[derive(Args, Debug, Clone)]
pub struct InitArgs {
    #[arg(
        long,
        default_value = "json",
        help = "Configuration format: json or toml"
    )]
    pub format: ConfigFormat,
    #[arg(short, long, help = "Overwrite the config file if it exists")]
    pub force: bool,
}

#[derive(Args, Debug, Clone)]
pub struct StatsArgs {
    #[arg(value_hint = ValueHint::AnyPath, help = "Path to scan (defaults to current directory)")]
    pub path: Option<PathBuf>,
    #[arg(
        short,
        long,
        value_delimiter = ',',
        help = "Tags to search for (comma-separated)"
    )]
    pub tags: Option<Vec<String>>,
    #[arg(
        short,
        long,
        value_delimiter = ',',
        help = "File patterns to include (glob patterns, comma-separated)"
    )]
    pub include: Option<Vec<String>>,
    #[arg(
        short,
        long,
        value_delimiter = ',',
        help = "File patterns to exclude (glob patterns, comma-separated)"
    )]
    pub exclude: Option<Vec<String>>,
    #[arg(long, help = "Output results in JSON format")]
    pub json: bool,
    #[arg(long, help = "Plain output: no color, no symbols, no hyperlinks")]
    pub plain: bool,
    #[arg(long, help = "Ignore case when matching tags")]
    pub ignore_case: bool,
    #[arg(long, help = "Allow tags without a trailing colon")]
    pub no_require_colon: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum SortOrder {
    #[value(name = "file", help = "Sort by file path")]
    #[default]
    File,
    #[value(name = "line", help = "Sort by line number")]
    Line,
    #[value(name = "priority", help = "Sort by tag priority")]
    Priority,
    #[value(
        name = "age",
        help = "Sort by age from git blame, oldest first (implies --blame)"
    )]
    Age,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum FormatArg {
    #[value(help = "File-grouped tree")]
    Tree,
    #[value(help = "One line per item")]
    Flat,
    #[value(help = "JSON")]
    Json,
    #[value(help = "SARIF 2.1.0, for GitHub code scanning")]
    Sarif,
}

impl From<FormatArg> for todo_tree::printer::OutputFormat {
    fn from(format: FormatArg) -> Self {
        match format {
            FormatArg::Tree => Self::Tree,
            FormatArg::Flat => Self::Flat,
            FormatArg::Json => Self::Json,
            FormatArg::Sarif => Self::Sarif,
        }
    }
}

impl From<SortOrder> for todo_tree::core::SortOrder {
    fn from(order: SortOrder) -> Self {
        match order {
            SortOrder::File => Self::File,
            SortOrder::Line => Self::Line,
            SortOrder::Priority => Self::Priority,
            SortOrder::Age => Self::Age,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, clap::ValueEnum)]
pub enum ConfigFormat {
    #[default]
    #[value(name = "json", help = "Generate JSON config")]
    Json,
    #[value(name = "toml", help = "Generate TOML config")]
    Toml,
}

impl Cli {
    pub fn get_command(&self) -> Command {
        self.command
            .clone()
            .unwrap_or_else(|| Command::Scan(ScanCommand::default()))
    }
}

impl From<ScanArgs> for ListArgs {
    fn from(scan: ScanArgs) -> Self {
        Self {
            path: scan.path,
            tags: scan.tags,
            include: scan.include,
            exclude: scan.exclude,
            json: scan.json,
            plain: scan.plain,
            filter: None,
            fail_on: None,
            ignore_case: scan.ignore_case,
            no_require_colon: scan.no_require_colon,
        }
    }
}
