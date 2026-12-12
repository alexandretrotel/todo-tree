# Todo Tree

Find TODO-style comments in your codebase and show them as a tree.

![Demo of Todo Tree](https://raw.githubusercontent.com/alexandretrotel/todo-tree/main/assets/todo-tree.gif)

## Install

```bash
cargo install todo-tree
brew install alexandretrotel/todo-tree/todo-tree
nix run github:alexandretrotel/todo-tree
```

Installed as both `todo-tree` and `tt`.

## Usage

```bash
tt                              # scan the current directory
tt scan ./src --tags TODO,FIXME # scan a directory for specific tags
tt scan --since main            # only TODOs added or changed since main
tt scan --blame --sort age      # who added each TODO, oldest first
tt scan --group-by tag          # group by tag instead of by file
tt scan --fail-on FIXME,BUG     # exit with code 1 if any are found
tt stats                        # counts per tag and file
tt init                         # create a .todorc.json
tt completions zsh              # shell completions
tt man                          # man page
```

Scans respect `.gitignore`.

### Matching

By default a tag must be uppercase and followed by a colon: `TODO:` or `TODO(john):`. Use `--ignore-case` and `--optional-colon` to relax this.

### Output

| Flag | Values |
|------|--------|
| `--format` | `tree` (default), `json` or `sarif`. `stats` and `tags` take `text` or `json` |
| `--group-by` | `file` (default) or `tag`, for the tree format only |
| `--color` | `auto` (default, honors `NO_COLOR`), `always` or `never` |
| `-q` | Print only results |

### Exit codes

`0` when nothing matched `--fail-on`, `1` when something did, `2` on any error.

## CI

Fail a branch that adds TODOs. Only lines the branch adds or changes count:

```bash
tt scan --since origin/main --fail-on TODO,FIXME
```

The [GitHub Action](https://github.com/alexandretrotel/todo-tree-action) does the same and comments on pull requests with the TODOs they add.

## Configuration

Run `tt init` or add a `.todorc.json`:

```json
{
  "tags": ["TODO", "FIXME", "BUG", "NOTE", "HACK", "WARN", "PERF"],
  "include": ["*.rs", "*.ts"],
  "exclude": ["target/**", "node_modules/**"],
  "max_depth": 3
}
```

The nearest `.todorc.json` in the current or a parent directory is used, or the file given with `--config`. CLI flags override it. Unknown keys are errors.

| Key | Flag | Default |
|-----|------|---------|
| `tags` | `--tags` | Built-in tags |
| `include` | `--include` | All files |
| `exclude` | `--exclude` (adds to the list) | None |
| `format` | `--format` | `tree` |
| `group_by` | `--group-by` | `file` |
| `color` | `--color` | `auto` |
| `ignore_case` | `--ignore-case` | `false` |
| `optional_colon` | `--optional-colon` | `false` |
| `hidden` | `--hidden` | `false` |
| `follow` | `--follow` | `false` |
| `max_depth` | `--max-depth` | Unlimited |
| `custom_pattern` | | A regex replacing the tag pattern, with `$TAGS` standing for the tag list |

## Acknowledgments

Inspired by the [Todo Tree](https://marketplace.visualstudio.com/items?itemName=Gruntfuggly.todo-tree) VS Code extension.

## License

GPL-3.0-or-later
