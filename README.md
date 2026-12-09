# OneDown

Convert HTML to Markdown.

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
Any argument following `--` is considered a file path.

If paths are omitted, the programme will read from standard input.
