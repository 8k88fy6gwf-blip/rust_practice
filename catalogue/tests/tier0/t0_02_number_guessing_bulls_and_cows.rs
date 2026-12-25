#[test]
fn ordering_feedback() {
    assert_eq!(compare_guess(42, 10), std::cmp::Ordering::Less);
    assert_eq!(compare_guess(42, 42), std::cmp::Ordering::Equal);
    assert_eq!(compare_guess(42, 99), std::cmp::Ordering::Greater);
}

#[test]
fn bulls_and_cows_exact_and_misplaced() {
    assert_eq!(
        score_bulls_and_cows("1807", "7810").unwrap(),
        Score { bulls: 1, cows: 3 }
    );
    assert_eq!(
        score_bulls_and_cows("1123", "0111").unwrap(),
        Score { bulls: 1, cows: 1 }
    );
    assert_eq!(
        score_bulls_and_cows("1234", "1234").unwrap(),
        Score { bulls: 4, cows: 0 }
    );
    assert_eq!(
        score_bulls_and_cows("1234", "5678").unwrap(),
        Score { bulls: 0, cows: 0 }
    );
}

#[test]
fn invalid_guesses_return_errors() {
    assert_eq!(
        score_bulls_and_cows("1234", "123"),
        Err(GuessError::LengthMismatch { expected: 4, got: 3 })
    );
    assert_eq!(score_bulls_and_cows("1234", "12a4"), Err(GuessError::NonDigit));
}

#[test]
fn deterministic_generator_and_play_loop() {
    let code = generate_secret(7, 4, true);
    assert_eq!(code.len(), 4);
    assert!(code.bytes().all(|b| b.is_ascii_digit()));
    assert_eq!(code, generate_secret(7, 4, true));
    let mut chars: Vec<char> = code.chars().collect();
    chars.sort_unstable();
    chars.dedup();
    assert_eq!(chars.len(), 4);

    assert_eq!(play_guesses("1234", &["0000", "12a4", "1234", "9999"], 5), Some(3));
    assert_eq!(play_guesses("1234", &["0000", "1234"], 1), None);
}
