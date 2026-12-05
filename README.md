# Todo Tree

Find TODO-style comments in your codebase and show them as a tree.

![Demo of Todo Tree](https://raw.githubusercontent.com/alexandretrotel/todo-tree/main/assets/todo-tree.gif)

## Install

```bash
cargo install todo-tree
brew install alexandretrotel/todo-tree/todo-tree
nix run github:alexandretrotel/todo-tree
```

## Usage

Installed as both `todo-tree` and `tt`.

```bash
tt                              # scan the current directory
tt scan ./src --tags TODO,FIXME # scan a directory for specific tags
tt watch ./src                  # re-scan on file changes
tt scan --since main            # only TODOs added since main
tt scan --blame --sort age      # who added each TODO, oldest first
tt scan --fail-on FIXME,BUG     # exit with code 5 if any are found
tt list                         # flat list
tt stats                        # statistics
tt init                         # create a .todorc.json (--format toml)
tt completions zsh              # shell completions
tt man                          # man page
```

Scans respect `.gitignore`. Use `--format tree|flat|json|sarif` (or `--json`, `--flat`, `--plain`) to change the output, `--no-color` or `NO_COLOR` to disable colors, and `-q` to print only results. When `CI` is set, output defaults to JSON.

To stop TODOs from piling up in an existing codebase, save a baseline with `tt scan --json > todo-baseline.json` and run `tt scan --baseline todo-baseline.json --fail-on TODO,FIXME` in CI: only TODOs added after the baseline count.

By default a tag must be uppercase and followed by a colon (`TODO:` or `TODO(john):`). Relax this with `--ignore-case` and `--no-require-colon`.

There's also a [GitHub Action](https://github.com/alexandretrotel/todo-tree-action) that posts TODO summaries on pull requests.

## Configuration

Run `tt init` or add a `.todorc.json` / `.todorc.toml`:

```json
{
  "tags": ["TODO", "FIXME", "BUG", "NOTE", "HACK", "WARN", "PERF"],
  "include": ["*.rs", "*.ts"],
  "exclude": ["target/**", "node_modules/**"],
  "ignore_case": false,
  "require_colon": true
}
```

Config is searched in the current and parent directories, then in `$XDG_CONFIG_HOME/todo-tree/` or the platform config directory. Environment variables like `TODO_TREE_TAGS=TODO,FIXME` override the file, and CLI flags override both.

## Acknowledgments

Inspired by the [Todo Tree](https://marketplace.visualstudio.com/items?itemName=Gruntfuggly.todo-tree) VS Code extension.

## License

GPL-3.0-or-later
