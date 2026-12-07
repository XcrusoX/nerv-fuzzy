# nerv-fuzzy

Parallelized fuzzy word matcher in Rust using \`rayon\` and Levenshtein distance.

## Usage

~~~fish
cargo run --release -- <misspelled_word> <dictionary_file>
~~~

## Build

~~~fish
git clone https://github.com/XcrusoX/nerv-fuzzy.git
cd nerv-fuzzy
cargo build --release
~~~

## Behavior

- Reads lines from \`<dictionary_file>\` into a \`Vec<String>\` via \`BufReader\`.
- Computes Levenshtein distance in parallel across worker threads with \`par_iter()\` (\`rayon 1.8\`).
- Keeps entries with distance \`<= 2\`, sorts by distance, prints the top 15 matches, and reports elapsed time.
