use crate::domain::{ColorMode, GroupBy, OutputFormat, SortOrder};
use clap::{ArgGroup, Args, Parser, Subcommand, ValueHint};
use clap_complete::Shell;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "todo-tree",
    author,
    version,
    about = "A CLI tool to find and display TODO-style comments in your codebase",
    long_about = "A CLI tool to find and display TODO-style comments in your codebase\n\
\n\
Examples:\n\
  tt                                    Scan the current directory\n\
  tt scan ./src --tags TODO,FIXME       Scan for specific tags only\n\
  tt scan --tags BUG                    List only BUG items\n\
  tt stats --color never                Summary counts, no color"
)]
pub struct Cli {
    #[command(flatten)]
    pub global: GlobalOptions,

    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Args)]
#[command(next_help_heading = "Global options")]
pub struct GlobalOptions {
    #[arg(
        long,
        global = true,
        value_name = "WHEN",
        help = "When to use colors and hyperlinks [default: auto]"
    )]
    pub color: Option<ColorMode>,

    #[arg(
        short,
        long,
        global = true,
        help = "Only print results: no summary, progress, or status messages"
    )]
    pub quiet: bool,

    #[arg(
        long,
        global = true,
        value_hint = ValueHint::FilePath,
        help = "Path to config file"
    )]
    pub config: Option<PathBuf>,
}

#[derive(Subcommand)]
pub enum Command {
    #[command(visible_alias = "s", about = "Scan files and print TODO matches")]
    Scan(ScanArgs),
    #[command(visible_alias = "t", about = "Manage configured TODO tags")]
    Tags(TagsArgs),
    #[command(about = "Create a default configuration file")]
    Init {
        #[arg(short, long, help = "Overwrite the config file if it exists")]
        force: bool,
    },
    #[command(about = "Show summary stats for TODO matches")]
    Stats(StatsArgs),
    #[command(about = "Generate a shell completion script")]
    Completions {
        #[arg(help = "Shell to generate completions for")]
        shell: Shell,
    },
    #[command(about = "Generate a man page")]
    Man,
}

#[derive(Args, Default)]
pub struct SelectArgs {
    #[arg(value_hint = ValueHint::AnyPath, help = "Path to scan (defaults to current directory)")]
    pub path: Option<PathBuf>,
    #[arg(
        short,
        long,
        value_delimiter = ',',
        help = "Tags to search for (comma-separated, case-insensitive)"
    )]
    pub tags: Option<Vec<String>>,
    #[arg(
        long,
        value_delimiter = ',',
        help = "File patterns to include (glob patterns, comma-separated)"
    )]
    pub include: Option<Vec<String>>,
    #[arg(
        short = 'E',
        long,
        value_delimiter = ',',
        help = "File patterns to exclude (glob patterns, comma-separated)"
    )]
    pub exclude: Option<Vec<String>>,
    #[arg(
        long,
        value_name = "REF",
        help = "Only report TODOs on lines added or changed since REF, e.g. main (includes uncommitted changes)"
    )]
    pub since: Option<String>,
    #[arg(
        long,
        value_name = "FILE",
        value_hint = ValueHint::FilePath,
        help = "Hide TODOs already recorded in FILE, a saved `scan --format json` output"
    )]
    pub baseline: Option<PathBuf>,
    #[arg(
        short = 'd',
        long,
        help = "Maximum directory depth to scan [default: unlimited]"
    )]
    pub max_depth: Option<usize>,
    #[arg(short = 'L', long, help = "Follow symlinks when scanning")]
    pub follow: bool,
    #[arg(
        short = 'H',
        long,
        help = "Include hidden files and directories (.git is always skipped)"
    )]
    pub hidden: bool,
    #[arg(short = 'i', long, help = "Ignore case when matching tags")]
    pub ignore_case: bool,
    #[arg(long, help = "Also match tags without a trailing colon")]
    pub optional_colon: bool,
}

#[derive(Args, Default)]
pub struct OutputArgs {
    #[arg(long, value_enum, help = "Output format [default: tree]")]
    pub format: Option<OutputFormat>,
    #[arg(
        long,
        help = "Show who last changed each TODO line and when (git blame)"
    )]
    pub blame: bool,
    #[arg(long, default_value = "file", help = "Sort order for results")]
    pub sort: SortOrder,
    #[arg(
        long,
        value_enum,
        help = "Group tree output by file or tag [default: file]"
    )]
    pub group_by: Option<GroupBy>,
}

#[derive(Args, Default)]
pub struct FailOnArgs {
    #[arg(
        id = "fail_on",
        long = "fail-on",
        value_delimiter = ',',
        value_name = "TAGS",
        help = "Exit with code 1 if any of these tags are found (comma-separated)"
    )]
    pub tags: Option<Vec<String>>,
}

#[derive(Args, Default)]
pub struct ScanArgs {
    #[command(flatten)]
    pub select: SelectArgs,
    #[command(flatten)]
    pub output: OutputArgs,
    #[command(flatten)]
    pub fail_on: FailOnArgs,
}

#[derive(Args)]
#[command(group(ArgGroup::new("action").args(["format", "add", "remove", "reset"])))]
pub struct TagsArgs {
    #[arg(long, value_enum, help = "Output format [default: text]")]
    pub format: Option<ReportFormat>,
    #[arg(long, help = "Add a new tag to the configuration")]
    pub add: Option<String>,
    #[arg(long, help = "Remove a tag from the configuration")]
    pub remove: Option<String>,
    #[arg(long, help = "Reset tags to defaults")]
    pub reset: bool,
}

#[derive(Args)]
pub struct StatsArgs {
    #[command(flatten)]
    pub select: SelectArgs,
    #[arg(long, value_enum, help = "Output format [default: text]")]
    pub format: Option<ReportFormat>,
    #[command(flatten)]
    pub fail_on: FailOnArgs,
}

#[derive(Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum ReportFormat {
    #[value(help = "Human-readable text")]
    Text,
    #[value(help = "JSON")]
    Json,
}
