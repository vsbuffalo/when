# when

Browse files by *when* they were last modified — grouped into human time buckets,
newest at the bottom so the most recent work is always in view.

## Install

```sh
cargo install --path .
```

## Usage

```
when [PATH] [OPTIONS]
```

```sh
when                   # scan current directory
when ~/projects/myapp  # scan a specific directory
when --since 2h        # only files touched in the last 2 hours
when --since monday    # since Monday
when -d 3              # max depth 3
when -i                # interactive: fuzzy pick a file → open in $EDITOR
when -w                # watch mode: live refresh on changes
when -f                # files only, skip directories
when -c                # sort by created time instead of modified
when --all             # include gitignored files
when --json            # output as JSON
```

## Output

Files are grouped from oldest to newest. The most recent bucket appears
at the bottom for fast scanning.

```
[last week]
  M ./src/parser.rs      Wed 3/12
    ./Cargo.lock         Thu 3/13

[yesterday]
    ./README.md          Sun 3/16 11:42 PM

[today]
  M ./src/main.rs        10:23 AM
  ? ./notes.txt          2:47 PM

[just now]
  M ./src/lib.rs         43s ago

  12 files · 3 today · 1 just now
```

Git status symbols: `A` added · `M` modified · `?` untracked · `D` deleted · `R` renamed

Respects `.gitignore` by default. Use `--all` to include ignored files.

## Time expressions (`--since`)

| Expression | Meaning |
|-----------|---------|
| `2h` | last 2 hours |
| `30m` | last 30 minutes |
| `1d` | last day |
| `yesterday` | since yesterday midnight |
| `monday` | since Monday midnight |
