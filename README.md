# Suture (Rust TUI)

A Rust terminal UI tool for side-by-side file diff and visual merge.

## Features

- Side-by-side file view with line numbers
- Line-level diff: `Equal`, `Replace`, `LeftOnly`, `RightOnly`
- Color semantics: red background for deletions, green for additions, blue for merged preview
- Inline highlight for changed segments on `Replace` rows
- Interactive merge decisions per row (left, right, or both)
- Live merged-output preview that updates on each selection
- Conflict jump shortcuts and merged file export

## Run

```bash
cargo run -- <left_file> <right_file> -o <output_file>
```

Example:

```bash
cargo run -- a.txt b.txt -o merged.txt
```

After `cargo install --path .`, run:

```bash
st <left_file> <right_file> -o <output_file>
```

## Keybindings

- `j` / `k` or `Up` / `Down`: move selection
- `PageUp` / `PageDown`: page scroll
- `g` / `Home`: jump to top
- `G` / `End`: jump to bottom
- `h` / `1`: choose left for current row
- `l` / `2`: choose right for current row
- `b` / `3`: choose both for current row (`Replace` rows)
- `n` / `p`: next / previous conflict row
- `w`: write output and quit
- `q`: quit without saving

## Design Notes

- Uses `imara-diff` (Histogram + line postprocessing) to build hunks
- Consecutive `Delete + Insert` entries are paired as `Replace`
- Preserves trailing newline when either input has one (for non-empty output)

## Limitations

- UTF-8 text files only
- Very large files can still increase memory usage
