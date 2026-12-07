use rayon::prelude::*;
use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::time::Instant; // The multithreading payload

fn levenshtein_distance(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let len_a = a_chars.len();
    let len_b = b_chars.len();

    let mut dp = vec![0; (len_a + 1) * (len_b + 1)];

    for i in 0..=len_a {
        dp[i * (len_b + 1)] = i;
    }
    for j in 0..=len_b {
        dp[j] = j;
    }

    for i in 1..=len_a {
        for j in 1..=len_b {
            let cost = if a_chars[i - 1] == b_chars[j - 1] {
                0
            } else {
                1
            };

            let delete = dp[(i - 1) * (len_b + 1) + j] + 1;
            let insert = dp[i * (len_b + 1) + (j - 1)] + 1;
            let substitute = dp[(i - 1) * (len_b + 1) + (j - 1)] + cost;

            dp[i * (len_b + 1) + j] = delete.min(insert).min(substitute);
        }
    }
    dp[len_a * (len_b + 1) + len_b]
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("USAGE: nerv-fuzzy <misspelled_word> <dictionary_file>");
        std::process::exit(1);
    }

    let target = &args[1];
    let file_path = &args[2];

    // Read the dictionary into a RAM vector first to isolate CPU time
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);
    let words: Vec<String> = reader.lines().filter_map(Result::ok).collect();

    println!("\x1b[1;34mN.E.R.V. FUZZY LOGIC ENGINE ACTIVE (32-THREAD RAYON)...\x1b[0m");
    println!("Target word: \x1b[33m{}\x1b[0m\n", target);

    let start = Instant::now();

    // Rayon parallel iterator: Shards the array across all 32 threads automatically
    let mut best_matches: Vec<(String, usize)> = words
        .par_iter()
        .map(|word| {
            let distance = levenshtein_distance(target, word);
            (word.clone(), distance)
        })
        .filter(|(_, dist)| *dist <= 2)
        .collect();

    best_matches.sort_by_key(|k| k.1);

    let duration = start.elapsed();

    println!("\x1b[32m[+] Top Matches:\x1b[0m");
    for (i, (word, dist)) in best_matches.iter().take(15).enumerate() {
        println!("  {}. {} (Distance: {})", i + 1, word, dist);
    }

    println!("\nProcessed in: \x1b[36m{:?}\x1b[0m", duration);
    Ok(())
}
