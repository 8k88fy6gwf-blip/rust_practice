//! Project 0.02: Number Guessing & Bulls-and-Cows Game — Reference Solution.

use std::cmp::Ordering;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Score {
    pub bulls: usize,
    pub cows: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuessError {
    LengthMismatch { expected: usize, got: usize },
    NonDigit,
}

pub fn compare_guess(secret: u32, guess: u32) -> Ordering {
    guess.cmp(&secret)
}

pub fn score_bulls_and_cows(secret: &str, guess: &str) -> Result<Score, GuessError> {
    let sb = secret.as_bytes();
    let gb = guess.as_bytes();
    if sb.len() != gb.len() {
        return Err(GuessError::LengthMismatch {
            expected: sb.len(),
            got: gb.len(),
        });
    }
    if !sb.iter().chain(gb.iter()).all(|b| b.is_ascii_digit()) {
        return Err(GuessError::NonDigit);
    }

    let mut bulls = 0;
    let mut secret_counts = [0usize; 10];
    let mut guess_counts = [0usize; 10];

    for (&s, &g) in sb.iter().zip(gb.iter()) {
        if s == g {
            bulls += 1;
        } else {
            secret_counts[(s - b'0') as usize] += 1;
            guess_counts[(g - b'0') as usize] += 1;
        }
    }

    let cows = secret_counts
        .iter()
        .zip(guess_counts.iter())
        .map(|(&sc, &gc)| sc.min(gc))
        .sum();

    Ok(Score { bulls, cows })
}

pub fn generate_secret(seed: u64, len: usize, unique_digits: bool) -> String {
    let target = if unique_digits { len.min(10) } else { len };
    let mut state = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut used = [false; 10];
    let mut out = String::with_capacity(target);

    while out.len() < target {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let digit = ((state >> 33) % 10) as usize;
        if unique_digits && used[digit] {
            continue;
        }
        used[digit] = true;
        out.push((b'0' + digit as u8) as char);
    }
    out
}

pub fn play_guesses(secret: &str, guesses: &[&str], max_turns: usize) -> Option<usize> {
    for (idx, &guess) in guesses.iter().take(max_turns).enumerate() {
        if let Ok(score) = score_bulls_and_cows(secret, guess) {
            if score.bulls == secret.len() {
                return Some(idx + 1);
            }
        }
    }
    None
}
