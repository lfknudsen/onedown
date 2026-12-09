# OneDown

Although the end-goal is a little more advanced, this programme currently
converts HTML to Markdown, either by reading files or through standard input.

## Setup

```
cargo build -r
```

Then move the new executable file in `target/release` to a location on your
PATH.

## Usage

```
onedown [OPTIONS] [<path(s)>...]

Options:
-v, --version               Print version to stdout and exit.
-h, --help                  Print help message to stdout and exit.
```

Single-flag arguments can be combined.\
Any arguments following `--` are considered file paths.\
If no arguments are provided, the help message is displayed. In order to read from stdin
without any flags active, provide just `--`.

If paths are omitted, the programme will read from standard input.
