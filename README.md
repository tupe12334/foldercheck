# foldercheck

Fail CI when a folder holds too many files.

A folder with 30 files mixes unrelated code. Small folders force you to group related files together (colocation) and to split by responsibility. `foldercheck` counts the files directly inside each folder and fails when a count goes over your limit.

```console
$ foldercheck --max 10 --pattern "**/*.rs"
error: src/ has 13 files matching `**/*.rs` (max 10)
error: src/display/ has 15 files matching `**/*.rs` (max 10)
foldercheck: 2 folder(s) over the limit
```

It is the folder-level partner of [linecheck](https://github.com/tupe12334/linecheck), which limits lines per file.

## Install

```sh
cargo install foldercheck
```

## Use

```sh
foldercheck                                # uses ./foldercheck.yml, else max 10 files per folder
foldercheck path/to/repo                   # check another folder
foldercheck --max 10 --pattern "**/*.rs"   # no config file: max 10 .rs files per folder
foldercheck --config ci/foldercheck.yml
```

Exit code `1` means at least one folder is over an `error` limit. Warnings print but do not fail.

Files in `.gitignore` and hidden files (`.git`, `.github`) are not counted.

## Config

Put `foldercheck.yml` in the folder you check:

```yaml
rules:
  # The first rule that matches a file owns it.
  - pattern: "**/*_test.rs"
    error: 20
  - pattern: "**/*.rs"
    warn: 7
    error: 10
    message: "Group related files in a sub-folder"
  - pattern: "**/*"
    error: 15
exclude:
  - "generated/**"
```

| Field     | Meaning                                                                |
| --------- | ---------------------------------------------------------------------- |
| `pattern` | Glob matched against the file path from the checked folder              |
| `warn`    | More matching files than this in one folder prints a warning           |
| `error`   | More matching files than this in one folder fails the run              |
| `message` | Text shown with each violation of the rule                             |
| `exclude` | Globs for files that are never counted                                 |

Each rule needs `warn`, `error` or both. Counts are per folder and per rule, for files directly in that folder (not in sub-folders).

## CI

### GitHub Actions

```yaml
- uses: actions/checkout@v4
- uses: tupe12334/foldercheck@v0.1.1
  with:
    args: --max 10 --pattern "**/*.rs" # optional, default: foldercheck.yml
```

### Any CI

```sh
cargo install foldercheck --locked
foldercheck
```

### pre-commit

```yaml
repos:
  - repo: https://github.com/tupe12334/foldercheck
    rev: v0.1.1
    hooks:
      - id: foldercheck
```

## Related projects

- [moadim](https://moadim.io/) — loop engineering: build, schedule & run agent loops.

## License

MIT
