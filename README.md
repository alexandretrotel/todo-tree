# Todo Tree

A command-line tool that finds TODO-style comments in your codebase and shows them as a tree, inspired by the VS Code [Todo Tree](https://marketplace.visualstudio.com/items?itemName=Gruntfuggly.todo-tree) extension.

![Demo of Todo Tree](https://raw.githubusercontent.com/alexandretrotel/todo-tree/main/assets/todo-tree.gif)

## Features

- Parallel recursive scanning that respects `.gitignore`
- Watch mode (`tt watch`) that re-scans as files change
- Built-in tags (TODO, FIXME, BUG, NOTE, HACK, WARN, PERF, ...) plus custom ones
- Tree, flat list, and JSON output, with priority-based colors
- Clickable file links in supported terminals
- `.todorc` config in JSON or TOML
- A [GitHub Action](https://github.com/alexandretrotel/todo-tree-action) that posts TODO summaries on pull requests

## Installation

```bash
# Cargo
cargo install todo-tree

# Homebrew (macOS/Linux)
brew tap alexandretrotel/todo-tree
brew install todo-tree

# From source
git clone https://github.com/alexandretrotel/todo-tree.git
cd todo-tree
cargo install --path .
```

### Nix (flakes)

```bash
nix run github:alexandretrotel/todo-tree
nix shell github:alexandretrotel/todo-tree
```

Without flakes enabled, add `--extra-experimental-features "nix-command flakes"`. To install system-wide, add the flake as an input and reference the package:

```nix
# flake.nix
inputs.todo-tree.url = "github:alexandretrotel/todo-tree";

# configuration.nix
environment.systemPackages = [
  todo-tree.packages.${pkgs.stdenv.hostPlatform.system}.todo-tree
];
```

## Usage

The binary is installed as both `todo-tree` and `tt`.

```bash
tt                              # scan the current directory
tt scan ./src                   # scan a directory
tt scan --tags TODO,FIXME,BUG   # only these tags
tt watch ./src                  # re-scan on file changes
tt watch --debounce-ms 500      # debounce window (default 250ms)
tt list                         # flat list
tt tags                         # show configured tags
tt stats                        # statistics
tt init                         # create .todorc.json (--format toml for TOML)
tt completions zsh > /usr/local/share/zsh/site-functions/_tt
tt man > /usr/local/share/man/man1/tt.1
```

`tt watch` (alias `tt w`) takes the same flags as `tt scan`. File events go through the same `.gitignore` and `--include`/`--exclude` rules, so changes in `target/` or `node_modules/` don't trigger a re-scan.

### Output

`--json` switches any command to JSON, `--flat` gives an ungrouped list (`scan` and `watch`), and `--plain` prints uncolored, unlinked text (implies `--flat` unless `--json` is set). When the `CI` environment variable is set, output defaults to JSON; an explicit `--json` or `--flat` overrides this. Scans longer than a second show a "Scanning..." indicator on stderr when it is a terminal.

Colors turn off with `--no-color` or [`NO_COLOR`](https://no-color.org/). Clickable links (OSC 8) work in iTerm2, WezTerm, Hyper, VS Code, GNOME Terminal (VTE 0.50+), Konsole, Alacritty, and Ghostty.

### Exit codes

| Code | Meaning |
| ---- | ------- |
| 0 | Success |
| 1 | Unclassified error |
| 2 | Command-line usage error |
| 3 | Config file exists but can't be parsed |
| 4 | Filesystem error (bad path, permissions, ...) |

## Configuration

Put a `.todorc.json` or `.todorc.toml` in your project root, or run `tt init`. If the file exists, `tt init` asks before overwriting; `--force` overwrites, and the global `--no-input` flag fails instead of prompting.

```json
{
  "tags": ["TODO", "FIXME", "BUG", "NOTE", "HACK", "XXX", "WARN", "PERF"],
  "include": ["*.rs", "*.py", "*.js", "*.ts"],
  "exclude": ["target/**", "node_modules/**", "dist/**"],
  "json": false,
  "flat": false,
  "no_color": false,
  "ignore_case": false,
  "require_colon": true
}
```

The TOML file uses the same keys.

Config is looked up in this order: `.todorc`, `.todorc.json`, `.todorc.toml` in the current directory, then parent directories, then `$XDG_CONFIG_HOME/todo-tree/config.json` or `config.toml` (falling back to the platform config directory, e.g. `~/.config` on Linux or `~/Library/Application Support` on macOS).

Environment variables override the config file: `TODO_TREE_TAGS`, `TODO_TREE_INCLUDE`, `TODO_TREE_EXCLUDE` (comma-separated), and `TODO_TREE_JSON`, `TODO_TREE_FLAT`, `TODO_TREE_NO_COLOR`, `TODO_TREE_IGNORE_CASE`, `TODO_TREE_REQUIRE_COLON` (booleans). Precedence, highest first: CLI flags, environment variables, `.todorc`, built-in defaults.

```bash
TODO_TREE_TAGS=TODO,FIXME TODO_TREE_NO_COLOR=1 tt
```

## Tag matching

By default a tag must be uppercase and followed by a colon, which keeps false positives down. An optional author in parentheses is allowed.

```rust
// TODO: found
// TODO(john): found
// todo: not found (lowercase)
// TODO not found (no colon)
```

Relax this with `--ignore-case` and `--no-require-colon`, or `"ignore_case": true` and `"require_colon": false` in `.todorc`.

## Contributing

Pull requests are welcome.

## License

GPL-3.0-or-later
