# Todo Tree

Find TODO-style comments in your codebase and show them as a tree.

![Demo of Todo Tree](https://raw.githubusercontent.com/alexandretrotel/todo-tree/main/assets/todo-tree.gif)

## Install

```bash
cargo install todo-tree
nix run github:alexandretrotel/todo-tree
```

Prebuilt binaries for Linux, macOS and Windows are on [GitHub Releases](https://github.com/alexandretrotel/todo-tree/releases).

## Usage

Installed as both `todo-tree` and `tt`.

```bash
tt                              # scan the current directory
tt scan ./src --tags TODO,FIXME # scan a directory for specific tags
tt watch ./src                  # re-scan on file changes
tt scan --since main            # only TODOs added or changed since main
tt scan --blame --sort age      # who added each TODO, oldest first
tt scan --fail-on FIXME,BUG     # exit with code 5 if any are found
tt scan --group-by-tag          # group by tag, one line per TODO
tt stats                        # statistics
tt init                         # create a .todorc.json
tt completions zsh              # shell completions
tt man                          # man page
```

Scans respect `.gitignore`. Two flags control the output:

- `--format` picks the shape: `tree` (default), `json` or `sarif` (not for `watch`). `stats` and `tags` take `--format text|json`.
- `--no-color` (or a non-empty `NO_COLOR`) turns off colors and hyperlinks.

`--group-by-tag` needs the tree format and is an error with any other. Use `-q` to print only results.

To stop TODOs from piling up in an existing codebase, save a baseline with `tt scan --format json > todo-baseline.json` and run `tt scan --baseline todo-baseline.json --fail-on TODO,FIXME` in CI: only TODOs added after the baseline count.

By default a tag must be uppercase and followed by a colon (`TODO:` or `TODO(john):`). Relax this with `--ignore-case` and `--no-require-colon`.

There's also a [GitHub Action](https://github.com/alexandretrotel/todo-tree-action) that posts TODO summaries on pull requests.

## Configuration

Run `tt init` or add a `.todorc.json`:

```json
{
  "tags": ["TODO", "FIXME", "BUG", "NOTE", "HACK", "WARN", "PERF"],
  "include": ["*.rs", "*.ts"],
  "exclude": ["target/**", "node_modules/**"],
  "no_color": false,
  "ignore_case": false,
  "require_colon": true
}
```

Set `"format"` (`tree`, `json` or `sarif`) to replace the default output of `scan` and `watch`. Unknown keys are errors.

The nearest `.todorc.json` in the current or a parent directory is used, or the file given with `--config`. CLI flags override it.

## Acknowledgments

Inspired by the [Todo Tree](https://marketplace.visualstudio.com/items?itemName=Gruntfuggly.todo-tree) VS Code extension.

## License

GPL-3.0-or-later
