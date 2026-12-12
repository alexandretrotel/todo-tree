# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## todo-tree-5.0.0

Fewer ways to do the same thing: one JSON config file, flag names shared with ripgrep and fd, lint-style exit codes, and no features that `--since` or other tools already cover.

### Breaking Changes

- Flags follow ripgrep and fd:
  - `-i` is now `--ignore-case`. `--include` has no short form.
  - `-e` for `--exclude` is now `-E`.
  - `--depth` is renamed `--max-depth` (still `-d`).
  - `--follow-links` is renamed `--follow` (`-L`).
  - `--no-color` and the `no_color` config key are replaced by `--color <auto|always|never>` and `"color"`. `NO_COLOR` and `CLICOLOR_FORCE` still apply in `auto`.
- `--no-require-colon` and the `require_colon` config key are replaced by `--optional-colon` and `optional_colon` (default `false`). Replace `"require_colon": false` with `"optional_colon": true`.
- `--group-by-tag` is replaced by `--group-by <file|tag>` (default `file`).
- Exit codes follow the lint-tool convention: `0` when nothing matched `--fail-on`, `1` when `--fail-on` matched, `2` for any error (usage, config, I/O or git). Before, `--fail-on` exited `5`, config errors `3`, I/O errors `4`, and other errors `1`.
- Config is a single JSON file: the nearest `.todorc.json`, or the file given with `--config`. CLI flags override it, and nothing else is read, so a scan gives the same result on every machine.
  - The global config (`$XDG_CONFIG_HOME/todo-tree/config.{json,toml}` or the platform config directory) is no longer read. Use a shell alias or `--config` for per-user defaults.
  - TOML config is removed: `.todorc.toml` is no longer read and `tt init --format` is gone. Convert the file to `.todorc.json`.
  - An extensionless `.todorc` is no longer recognized. Rename it to `.todorc.json`.
  - `TODO_TREE_*` environment variables are no longer read. Pass the matching flag instead (`--tags`, `--format`, `--exclude`, ...). `NO_COLOR` still works.
  - List keys (`tags`, `include`, `exclude`) must be JSON arrays. A comma-separated string is an error. Flags must be `true` or `false`.
- The `flat` output format is removed (`--format flat` and `"format": "flat"`). `tree` is the human format and `json`/`sarif` the machine formats. For one `path:line:col` line per item, use `--group-by tag`. To script, use `--format json`, for example `tt scan --format json | jq -r '.files[] | .path as $p | .items[] | "\($p):\(.line) [\(.tag)] \(.message)"'`.
- `scan --format json` prints only `files`. The `summary` object is gone; use `stats --format json` for counts. Items no longer have a `priority` field.
- `--depth 0` (now `--max-depth 0`) scans only the given directory instead of meaning "unlimited". Omit `--max-depth` for no limit.

### Removed

- `watch` (and its `w` alias). Re-run `tt scan` instead, for example from your editor or a file watcher such as `watchexec -e rs tt scan`.
- `--baseline`. To fail CI only on new TODOs, use `tt scan --since origin/main --fail-on TODO,FIXME`.
- `--sort line`: items within a file were already in line order, so it produced the same output as `--sort file`.
- `--verbose`/`-v`. Errors already print their full cause chain.
- `--no-input`. `init` never prompts when stdin is not a terminal, and `--force` overwrites without asking.
- `FORCE_COLOR`. Use `CLICOLOR_FORCE=1` to force colors when output is not a terminal.
- The settings list printed by `init`. See the README for the config keys.
- The "Scanning..." progress indicator shown on stderr for scans longer than a second.

### Added

- `group_by`, `hidden`, `follow` and `max_depth` config keys, matching `--group-by`, `--hidden`, `--follow` and `--max-depth`.
- `-H` as a short form of `--hidden`.

### Fixed

- `tags --add`, `--remove` and `--reset` edit only the tags of the nearest `.todorc.json` (or `--config`). They used to write the whole resolved config into it, and created a new file when run from a subdirectory.
- `tags` honors `--color`. It used to read only the config file.
- `--group-by tag` honors `--sort`. It used to always list items in path order.
- An unset `custom_pattern` is no longer written to the config as `null`.
- An invalid `.todorc.json` in a parent directory is reported as an error instead of being skipped silently, the same as one in the scanned directory.
- The `Examples` heading in `--help` no longer prints raw escape codes.

### Changed

- Scanning is about twice as fast. Files that are not valid UTF-8 are read lossily instead of being skipped, and files with a NUL byte in their first 8 KiB are skipped as binary.
- A misspelled `--tags` value is reported up front as `Unknown tag 'FIXM' (did you mean 'FIXME'?)` instead of after the scan as `No matches for tag ...`.
- `stats --format json` lists `total_count`, `files_with_todos`, `files_scanned`, `items_per_file`, `tag_counts` and `duration_ms`, in that order.
- The tree format shows the author before the message (`[L1] TODO: (bob) message`), the same as `--group-by tag`. It used to appear after the tag (`[L1] TODO (bob): message`).
- Building from source needs Rust 1.91 or newer.
- CI checks for unused dependencies with `cargo-shear` instead of `cargo-machete`.

## todo-tree-4.0.0

Output flags are reduced to one per question: `--format` sets the output format and `--no-color` turns off color. Combinations that used to resolve silently are now errors.

### Breaking Changes

- `list` (and its `l`/`ls` aliases) is removed. Use `scan --format flat`, or set `"format": "flat"` in `.todorc`. Replace `list --filter TAG` with `scan --tags TAG`, which also accepts several tags. A `--tags` value with no matches that is close to a known tag now prints `No matches for tag 'FIXM' (did you mean 'FIXME'?)` on `scan`, `watch` and `stats`.
- `--json`, `--flat` and `--plain` are removed from `scan` and `watch`. Use `--format json`, `--format flat`, or `--no-color` (which no longer changes the format).
- `stats` and `tags` take `--format text|json` instead of `--json`, and `stats --plain` is removed in favor of the global `--no-color`.
- `CI` no longer switches the output to JSON. It only hides the progress spinner. Pass `--format json` explicitly in CI.
- The `json` and `flat` config keys (and `TODO_TREE_JSON`/`TODO_TREE_FLAT`) are replaced by `format` (`tree`, `flat`, `json` or `sarif`), which sets the default for `scan` and `watch`. A command-line `--format` now always overrides it. Before, a config `json: true` won over `--flat`.
- Unknown keys in `.todorc` and unknown `TODO_TREE_*` variables are config errors (exit code `3`) instead of being ignored. The error lists the valid keys.
- `--group-by-tag` with any format other than `tree` is an error instead of being ignored.
- `watch --format sarif` is an error. SARIF is a single document, so use `scan --format sarif`.
- `tags --format` cannot be combined with `--add`, `--remove` or `--reset`, and only one of those three can be given at a time. Before, the first one silently won.

### Fixed

- An invalid `custom_pattern` (in `.todorc` or `TODO_TREE_CUSTOM_PATTERN`) printed a panic and exited with code `101`. It now reports which pattern is invalid and exits with the config error code `3`.
- `watch` reports invalid `--include`/`--exclude` patterns with the same message as `scan`, and both name which kind of pattern failed (`Invalid include pattern: [`).

### Changed

- `todo-tree` and `tt` are built from one shared library target instead of compiling the whole program twice. The library exposes no API and is not meant to be used as a dependency.
- `--since` diffs against the merge base in a single `git diff --merge-base` call and computes changes once per scan instead of twice, so it is about twice as fast. It needs git 2.30 or newer, and an unknown ref is reported as `git diff failed: fatal: bad revision '<ref>'`.

## todo-tree-3.0.0

Consistency release: every command shares the same scan pipeline, flags, and output conventions.

### Breaking Changes

- `stats --json` uses the same field names as `scan --json`: `total_items` is now `total_count`.
- `tags --remove` exits with code `1` when the tag doesn't exist.
- Tags are case-insensitive identifiers: `--tags`, `.todorc`, and `TODO_TREE_TAGS` are uppercased, so `--tags todo` matches `TODO:` (lowercase `todo:` still needs `--ignore-case`).
- `--group-by-tag` lines use the same `path:line:col` location as flat output.
- The crate is CLI-only: the `todo_tree` library is no longer published (it had no known dependents). Use todo-tree 2.x if you depend on the library. docs.rs no longer builds API docs.
- All code comments, including doc comments, were removed.

### Added

- `list` accepts every `scan` flag (`--since`, `--blame`, `--baseline`, `--format`, `--sort`, `--depth`, `--hidden`, ...).
- `stats` accepts `--since`, `--baseline`, `--depth`, `--hidden`, `--follow-links`, and `--fail-on`.

### Fixed

- Flat output (`--flat`, `--plain`, `list`) honors `--sort`.
- `--hidden` no longer scans `.git/`.
- `list --filter` reported one extra file scanned per matching file.
- `stats` columns are aligned when colored.
- Tag counts are in the same order on every run (count, then name; JSON keys alphabetical), and `--group-by-tag` lists files in path order.
- Flat and grouped output show the author (`(alice)`) like the tree.
- `-q` also quiets `stats` headings and `init`/`tags` status messages.
- `--verbose` errors keep the `error:` prefix.
- Headings are bold without underline or trailing colon everywhere (`TODO statistics`, `By tag`, `Configured tags`).
- Typo suggestions use the same `(did you mean 'X'?)` wording.
- `--plain` help describes what it does with `--format`.

## todo-tree-2.0.0

### Added

- `scan --since <ref>`: only report TODOs on lines added since the merge-base with `<ref>`, including uncommitted changes and untracked files. TODOs that only moved are not reported.
- `scan --blame`: show who last changed each TODO line and when (`alice, 3y ago`, or `uncommitted`). Also included in JSON as `blame`.
- `scan --sort age`: oldest TODOs first (implies `--blame`).
- `scan --baseline <file>`: hide TODOs recorded in a saved `scan --json` output, matched by path, tag and message so moved items still match.
- `scan --format tree|flat|json|sarif`. SARIF 2.1.0 output works with GitHub code scanning; paths are relative to the git repository root.
- `scan --fail-on <tags>` and `list --fail-on <tags>`: exit with code `5` when a matching TODO is found.
- `-q`/`--quiet` global flag: print only results.

### Changed

- Errors are a short `error:` line plus causes; the full report needs `--verbose` or `RUST_BACKTRACE`. Error output is uncolored when stderr isn't a terminal or color is disabled.
- `NO_COLOR` disables color when set to any non-empty value (`NO_COLOR=1` used to fail).
- `--depth` is optional and unlimited by default.
- The summary line uses singular forms (`1 TODO item in 1 file`).
- Global flags are listed under a "Global options" heading in `--help`.
- Scanning a single file shows its file name instead of an empty path.
- Piping into a command that exits early (e.g. `| head`) no longer panics.
- `json`, `flat`, and `no_color` from `.todorc` and `TODO_TREE_*` variables now take effect (they were read but ignored).
- Invalid config values name the expected type (e.g. "expected a list of strings or a comma-separated string for key tags").
- The scan progress indicator is a spinner with elapsed time, and `init`'s overwrite prompt uses a standard `[y/N]` confirm on stderr.
- Replaced custom code with crates: `figment` (config and environment layering), `strsim` (tag suggestions), `indicatif` (progress), `dialoguer` (prompt), `serde-sarif` (typed SARIF), `anyhow` in the CLI in place of `color-eyre`. Also `owo-colors` in place of `colored` and `directories` in place of `dirs`.

### Breaking Changes (library)

- `TodoItem` has a new `blame` field.
- `OutputFormat` has a new `Sarif` variant and `SortOrder` a new `Age` variant.
- `display::priority_to_color` returns `owo_colors::AnsiColors` instead of `colored::Color`.
- Library functions return `todo_tree::Error` (a `thiserror` enum) instead of `color_eyre::Report`.
- `baseline::Baseline::parse` returns `serde_json::Result`.

## todo-tree-1.1.1

### Changed

- Usage examples in `--help` moved from `before_help` (printed on every `-h`/`--help` invocation) into `long_about` (printed only for the full `--help` output), keeping `-h`'s summary short while `--help` stays example-rich.
- The "Examples:" heading in `--help` is now styled bold+underline like clap's built-in `Usage:`/`Commands:` headers, instead of plain text.

## todo-tree-1.1.0

CLI improvements tracked against the [Command Line Interface Guidelines](https://clig.dev/).

### Added

- `--plain` flag on `scan`/`watch`/`list`/`stats`: uncolored, unlinked, script-friendly text output, distinct from `--json` (implies `--flat` unless `--json` is also set).
- `completions <shell>` subcommand (bash/zsh/fish/powershell/elvish, via `clap_complete`), printing a completion script named for whichever binary (`todo-tree` or `tt`) generated it.
- `man` subcommand (via `clap_mangen`), printing a roff man page to stdout.
- `--no-input` global flag: disables interactive prompts (currently `tt init`'s overwrite confirmation), failing instead — for CI and scripted use.
- `tt init` now asks before overwriting an existing config file when stdin is a TTY, instead of always requiring `--force`.
- `TODO_TREE_TAGS`/`_INCLUDE`/`_EXCLUDE`/`_JSON`/`_FLAT`/`_NO_COLOR`/`_IGNORE_CASE`/`_REQUIRE_COLON` environment variables, layered between the config file and CLI flags (flags > env > config file > defaults).
- `tt tags --remove` and `tt list --filter` suggest the closest configured tag ("did you mean?") on a likely typo, via a new edit-distance `display::closest_match` helper.
- `--help` now leads with a block of common usage examples instead of only the flag/option listing.
- `scan`/`list`/`stats` and `tt watch`'s initial scan print a "Scanning <path>..." indicator to stderr if the scan is still running after a second (only when stderr is a TTY and outside CI).

### Changed

- Both binaries now return a specific exit code per failure mode instead of always exiting `1`: `3` for a config file that exists but couldn't be parsed, `4` for a filesystem error (bad path, permissions, ...), `1` for anything else (clap's own argument-parsing errors already exit `2`).
- Path-resolution and config-load/parse error messages now suggest a concrete next step (check existence/permissions, validate syntax) instead of only restating what failed.
- `tt watch` collapses consecutive identical filesystem-watcher errors into one line with a repeat count instead of re-printing the same message per event.

## todo-tree-1.0.0

### Breaking Changes
- **Config format**: YAML config support (`.todorc.yaml`/`.todorc.yml`/`config.yaml`/`config.yml`) has been removed in favor of TOML (`.todorc.toml`/`config.toml`). The `yaml_serde` dependency is gone; `toml` has been added. JSON config (`.todorc.json`) is unaffected.
- **`DEFAULT_REGEX` moved**: was `todo_tree::core::DEFAULT_REGEX`, now `todo_tree::parser::DEFAULT_REGEX`.
- **Library/binary split**: CLI argument parsing and subcommand implementations moved out of the `todo_tree` library and into the `todo-tree`/`tt` binaries. The library crate no longer exposes `run()`, `cli`, or `commands` — it is now a documented, side-effect-free library (`todo_tree::{config, core, parser, printer, scanner}`) suitable for use outside the CLI.
- **`todo_tree::display` added**: `priority_to_color` and `format_duration` are now public at `todo_tree::display::{priority_to_color, format_duration}` (previously crate-private `printer` helpers, separately duplicated in the `todo-tree`/`tt` binaries).
- **`todo_tree::core::types` split**: replaced by `todo_tree::core::{todo_item, file_result, summary, scan_result}`. The re-exported types (`TodoItem`, `FileResult`, `ScanSummary`, `ScanResult`) are unchanged at `todo_tree::core::*` and `todo_tree::*`.
- **Global config directory resolution**: now honors `$XDG_CONFIG_HOME` on every platform (previously only the OS-default config directory was checked, and XDG wasn't consulted on macOS/Windows at all).
- **`dirs` replaces `directories-next`** for platform/XDG directory resolution.
- **`Priority` renamed to `TodoPriority`**: was `todo_tree::core::Priority` (`src/core/priority.rs`), now `todo_tree::core::TodoPriority` (`src/core/todo_priority.rs`).
- **`tt workflow` command removed**: `tt workflow init` and everything backing it (GitHub Actions workflow-template generation) is gone. Use the [`todo-tree-action`](https://github.com/alexandretrotel/todo-tree-action) GitHub Action directly in a hand-written workflow file instead.

### Changed
- Reorganized `src/` so the `todo_tree` library and the `todo-tree`/`tt` binaries live in clearly separated trees (`src/` for the library, `src/bin/todo-tree/` and `src/bin/tt/` for the binaries). `tt` shares `todo-tree`'s CLI implementation via `#[path]`, with no runtime indirection.
- Bumped all dependencies to their latest stable versions, pinned at `major.minor` only.
- `Scanner::scan` now walks in parallel (`ignore::WalkBuilder::build_parallel`) across `ScanOptions::threads` workers instead of walking single-threaded; the `threads` option now does what it always claimed to.
- `Scanner` caches its `ignore::Overrides` after the first `scan()` call instead of rebuilding them on every call, since `tt watch` reuses one `Scanner` across many re-scans.
- `TodoParser::parse_file` does a cheap `memchr`-based byte scan for configured tags before validating UTF-8 and running the regex pass, skipping that cost entirely for files that can't match (lockfiles, bundled JS, binaries).
- Clickable OSC 8 hyperlink detection now delegates to the `supports-hyperlinks` crate instead of a hand-rolled `TERM_PROGRAM`/`COLORTERM`/`VTE_VERSION`/`KONSOLE_VERSION` allowlist, picking up terminals (Windows Terminal, kitty, ...) and SSH/TTY handling the old allowlist didn't cover.

### Fixed
- Clickable hyperlinks were previously emitted based on terminal-identifying env vars alone, with no check that stdout was actually a terminal; redirecting or piping `todo-tree`/`tt` output (e.g. `tt scan > out.txt`, `tt scan | grep TODO`) could embed raw OSC 8 escape codes in the non-interactive output. Detection now also requires stdout to be a TTY (or `FORCE_HYPERLINK` to be set).
- `tt stats` always matched tags case-insensitively, hardcoded and ignoring both `.todorc`'s `ignore_case` and (nonexistent) CLI overrides, unlike `scan`/`list`/`watch`, which default to case-sensitive matching. `tt stats` now shares the same config/CLI-driven matching (`--include`, `--exclude`, `--ignore-case`, `--no-require-colon`) and defaults as the other commands.

### Added
- `scan`/`tt` (default), `list`, `watch`, and `stats` now default to JSON output when a `CI` environment variable is set (the convention used by GitHub Actions, GitLab CI, CircleCI, Travis CI, and most other providers), instead of the human-oriented tree/flat/text output used locally. An explicit `--json` or `--flat` flag always takes precedence over this auto-detection.
- `documentation = "https://docs.rs/todo-tree"` in `Cargo.toml`; the crate now builds clean under `#![warn(missing_docs)]` with full public API documentation.
- `tt watch` (alias `tt w`) subcommand: re-scans and reprints on file changes, using `notify` + `notify-debouncer-mini` to coalesce bursts (`--debounce-ms` to tune, default 250ms). File-system events are filtered through the same `.gitignore`/`--include`/`--exclude` rules as a normal scan before triggering a re-scan, so changes under ignored directories (`target/`, `node_modules/`, ...) are skipped.
- `::` back in `DEFAULT_REGEX` as comment marker (removed in 0.3.0 over false positives), now line-start/whitespace-gated so `std::io::Error` still won't match.
- `todo_tree::core::SortOrder` and `ScanResult::sort_by`: result sorting (by file, line, or priority) is now part of the library's public API, not a CLI-only helper.
- `Config::load_or_default` and `Config::save_in_cwd`: the config discovery-with-fallback and save-to-current-directory helpers used by the CLI are now public `Config` methods, usable by library consumers directly.

### CI
- Rewrote `ci.yml` and added a dedicated `build-binaries.yml`, matching the workflow structure used in `dotfiles-manager`/`feedyourai`.
- Simplified `release.yml`: dropped an unnecessary `submodules: true` checkout option (this repo has none), a redundant `-p todo-tree` build flag, and merged the per-OS artifact upload steps into one.
- `todo-tree.yml` (this repo's own PR-scanning workflow) now tracks `todo-tree-action@main`.

## todo-tree-0.6.3

### Changed
- The published crate now uses an explicit `include` allowlist instead of an `exclude` denylist, so only `src/`, `Cargo.toml`, `README.md`, `LICENSE`, and `CHANGELOG.md` are shipped. `.gitignore`, the Nix flake files, and any future non-source files no longer end up in the package.

## todo-tree-0.6.0

### Changed
- Merged the `todo-tree-core` library crate into the `todo-tree` binary crate; the workspace is gone and the project is now a single crate. Core modules live under `todo_tree::core`. No user-facing CLI changes.

### Deprecated
- The standalone `todo-tree-core` crate on crates.io is no longer published. Depend on the `todo-tree` crate and use `todo_tree::core` for the library API instead.

## todo-tree-0.5.1

### Changed
- Removed unused `serde_json` dependency from `todo-tree-core`.
- Removed unused `glob` dependency from `todo-tree`.

### CI
- Added `cargo-machete` job to CI to catch unused dependencies on every PR.

## todo-tree-0.5.0

### Added
- Added `workflow init` command to scaffold `.github/workflows/todo-tree.yml`.
- Generated workflow template now pins `alexandretrotel/todo-tree-action@v1.0.3`.

### Documentation
- Documented GitHub Actions setup with `tt workflow init`.

## todo-tree-0.4.0

### Breaking Changes
- **Core API rename**: `Summary` is now `ScanSummary` and `ScanResult.summary` now uses `ScanSummary`.
- **License change**: Project license changed to GPLv3.

### Added
- **Core parser module** with exported `DEFAULT_REGEX`.
- **CLI display utilities** for color handling.

### Changed
- Refactored CLI scanner, parser, commands, and printer into smaller modules.
- Switched config handling dependencies to `yaml_serde` and `directories-next`.
- Updated CI/release workflows and README metadata/links.

### Removed
- Removed example `.todorc` files from the repository.
- Removed unused test dependencies and test files.

## todo-tree-0.3.0

### Breaking Changes

- **Default scanning now requires uppercase tags with colon**: By default, only `TODO:` format matches, not `todo:` or `TODO ` (without colon). This significantly reduces false positives in real-world codebases.
- **Case-sensitive matching is now the default**: Tags must be uppercase (TODO, FIXME, BUG) to match. Use `--ignore-case` to restore the old behavior.
- **Removed `::` from default comment markers**: Prevents false positives in Rust, C++, and other languages where `::` is used as a scope resolution operator (e.g., `std::io::Error` no longer matches the ERROR tag).

### Added

- **New `--ignore-case` flag**: Ignore case when matching tags (matches TODO, todo, Todo, etc.)
- **New `--no-require-colon` flag**: Allow tags without colon (e.g., `TODO something` without `:`)
- **New `require_colon` and `ignore_case` config options**: Control matching behavior in `.todorc` configuration files
- **Enhanced configuration**: Options can be set in `.todorc.json` or `.todorc.yaml` files
- **Comprehensive test suite**: Added 15+ new tests to prevent false positives

### Fixed

- **False positive**: `std::io::Error` in Rust/C++ code no longer matches ERROR tag
- **False positive**: `std::error` in C++ namespace no longer matches ERROR tag
- **False positive**: Variable names like `ERROR_CODE` no longer match ERROR tag
- **False positive**: Prose like "this is an error" no longer matches ERROR tag
- **False positive**: `Result<T, Error>` in Rust type definitions no longer matches ERROR tag

### Documentation

- Updated README with new scanning behavior and examples
- Added CHANGELOG to track version history
- Added migration guide for users upgrading from 0.2.x
- Improved documentation of default regex pattern

### Tests

- Added test for Rust scope resolution operator (`std::io::Error`)
- Added test for scope resolution with `::` operator
- Added test for C++ namespace resolution  
- Added tests for require-colon behavior
- Added tests for case-sensitive default behavior
- Added tests for variable names containing tag words
- Added tests for mixed-case tag matching

### Migration from 0.2.x to 0.3.0

If you want the old behavior (case-insensitive, no colon required), you have two options:

**Option 1: Command-line flags**
```bash
tt scan --ignore-case --no-require-colon
```

**Option 2: Configuration file** (`.todorc.json`)
```json
{
  "ignore_case": true,
  "require_colon": false
}
```

**Option 3: Configuration file** (`.todorc.yaml`)
```yaml
ignore_case: true
require_colon: false
```

## todo-tree-0.2.1

### Fixed
- Minor bug fixes and performance improvements
- Updated dependencies

### Changed
- Improved error messages
- Better handling of edge cases

## todo-tree-0.2.0

### Added
- Initial public release
- Tree and list output formats
- JSON output support
- Configuration file support (`.todorc.json`, `.todorc.yaml`)
- Configurable tags (TODO, FIXME, BUG, NOTE, HACK, etc.)
- Recursive directory scanning
- `.gitignore` respect
- Priority-based coloring
- Clickable terminal links (OSC 8)
- Multiple comment style support
- Statistics command
- Tags management commands
- Homebrew installation support
- Cargo installation support
- NixOS Flakes support

### Features
- Recursive directory scanning with `.gitignore` support
- Configurable tags with priority levels
- Beautiful tree view output
- Multiple output formats (tree, flat, JSON)
- Configuration file support
- Colored output with priority-based coloring
- Clickable links in supported terminals
- Fast parallel scanning
- Statistics and summary views

---

## Core Library Changelog

### todo-tree-core-0.3.0

#### Breaking Changes

- Changed default tag matching to require uppercase + colon
- Removed `::` from default comment markers to prevent false positives
- Config now uses `ignore_case` instead of `case_sensitive` for clearer semantics

#### Added

- New `require_colon` and `ignore_case` parameters in parser configuration
- Enhanced regex pattern builder with colon requirement option
- New `TodoParser::with_options()` method for full configuration control

#### Deprecated

- `TodoParser::with_regex()` is deprecated in favor of `with_options()`

### todo-tree-core-0.2.1

#### Fixed
- Minor type definition improvements
- Better priority handling

### todo-tree-core-0.2.0

#### Added
- Core types: `TodoItem`, `FileResult`, `ScanResult`, `Summary`
- Priority levels: Critical, High, Medium, Low
- Tag definitions with 17 default tags
- Extensible tag system
- Serialization support with serde
