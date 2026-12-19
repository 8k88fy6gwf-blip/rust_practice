//! Interactive quiz/mock runner over the Rust interview Q&A and flashcard banks.
//!
//! Usage:
//!   quiz_cli [--source questions|cards|embedded-questions|embedded-cards|embedded|all] [--count N] [--seed S] [--exam]
//!
//! In quiz mode: read the prompt, think, press Enter to reveal, then answer
//! `y`/`n` for whether you got it right. In `--exam` mode answers are shown
//! immediately without self-grading (for quick reading drills).
//! Flags can also be passed as `--source=cards`, etc.

use quiz_cli::{build_session, Card, Score};
use std::io::{self, BufRead, Write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut source = "all".to_string();
    let mut count = 0usize;
    let mut seed = 0u64;
    let mut exam = false;

    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        if let Some(v) = arg.strip_prefix("--source=") {
            source = v.to_string();
        } else if let Some(v) = arg.strip_prefix("--count=") {
            count = v.parse().unwrap_or(0);
        } else if let Some(v) = arg.strip_prefix("--seed=") {
            seed = v.parse().unwrap_or(0);
        } else if arg == "--source" || arg == "--count" || arg == "--seed" {
            if i + 1 < args.len() {
                i += 1;
                match arg.as_str() {
                    "--source" => source = args[i].clone(),
                    "--count" => count = args[i].parse().unwrap_or(0),
                    "--seed" => seed = args[i].parse().unwrap_or(0),
                    _ => {}
                }
            }
        } else if arg == "--exam" {
            exam = true;
        }
        i += 1;
    }

    let mut session = build_session(&source, count, seed);
    if session.is_empty() {
        eprintln!("no cards found for source {source}");
        std::process::exit(1);
    }
    if seed == 0 {
        // Time-based seed for non-deterministic order when user didn't pass one.
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        quiz_cli::shuffle(&mut session, t);
    }

    let stdin = io::stdin();
    let mut input = stdin.lock().lines();
    let mut score = Score::default();

    println!(
        "Loaded {} cards (source: {}, mode: {}). q/quit to stop.\n",
        session.len(),
        source,
        if exam { "exam" } else { "quiz" }
    );

    for (idx, card) in session.iter().enumerate() {
        let Card { front, back, .. } = card;
        println!("─ Card {}/{} ─", idx + 1, session.len());
        println!("Q: {front}");
        if exam {
            println!("A: {back}\n");
            continue;
        }
        println!("(press Enter to reveal, or type q to quit)");
        let Some(Ok(line)) = input.next() else { break };
        if line.trim().eq_ignore_ascii_case("q") {
            break;
        }
        println!("A: {back}");
        println!("Did you get it right? [y/n]");
        let Some(Ok(grade)) = input.next() else { break };
        if grade.trim().eq_ignore_ascii_case("q") {
            break;
        }
        let correct = grade.trim().eq_ignore_ascii_case("y");
        score.record(card, correct);
        println!();
    }

    if !exam && score.total > 0 {
        println!(
            "Score: {}/{} ({:.1}%)",
            score.correct,
            score.total,
            score.percent()
        );
        if !score.missed.is_empty() {
            println!("Review these next:");
            for m in &score.missed {
                println!("  - {m}");
            }
        }
        let _ = io::stdout().flush();
    }
}
