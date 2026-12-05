const ANSWERS: &[&str] = &const_str::split!(
    const_str::trim_ascii!(include_str!("../data/answers.txt")),
    "\n"
);
const VALID_GUESSES: &[&str] = &const_str::split!(
    const_str::trim_ascii!(include_str!("../data/valid_guesses.txt")),
    "\n"
);

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum LetterFeedback {
    Correct,
    Present,
    Absent,
}

pub fn evaluate_guess(guess: &str, target: &str) -> [LetterFeedback; 5] {
    let mut evaluation: [LetterFeedback; 5] = [LetterFeedback::Absent; 5];
    let mut guess_chars = [' '; 5];
    let mut target_chars = [' '; 5];

    for (i, c) in guess.chars().enumerate() {
        guess_chars[i] = c;
    }
    for (i, c) in target.chars().enumerate() {
        target_chars[i] = c;
    }
    for i in 0..5 {
        if guess_chars[i] == target_chars[i] {
            evaluation[i] = LetterFeedback::Correct;
            target_chars[i] = '!';
        }
    }

    for i in 0..5 {
        if evaluation[i] != LetterFeedback::Correct {
            let res = target_chars.iter().position(|&c| c == guess_chars[i]);
            if let Some(index) = res {
                evaluation[i] = LetterFeedback::Present;
                target_chars[index] = '!';
            }
        }
    }

    evaluation
}

pub fn validate_guess(input: &str) -> Result<String, &'static str> {
    let cleaned_guess = input.trim().to_lowercase();

    if cleaned_guess.len() != 5 {
        return Err("Guess should be 5 character long only!");
    }

    if !cleaned_guess.chars().all(char::is_alphabetic) {
        return Err("Guess can only have alphabets!");
    }

    if VALID_GUESSES
        .binary_search(&cleaned_guess.as_str())
        .is_err()
    {
        return Err("Please guess a valid word!");
    }

    Ok(cleaned_guess)
}

pub fn get_target_word() -> &'static str {
    let selected_index = rand::random_range(0..ANSWERS.len());

    ANSWERS[selected_index]
}

#[cfg(test)]
mod tests {
    use super::*;
    use LetterFeedback::*;

    #[test]
    fn test_exact_match() {
        assert_eq!(evaluate_guess("crane", "crane"), [Correct; 5]);
    }

    #[test]
    fn test_no_matches() {
        assert_eq!(evaluate_guess("bough", "crane"), [Absent; 5]);
    }

    #[test]
    fn test_anagram() {
        assert_eq!(
            evaluate_guess("nacre", "crane"),
            [Present, Present, Present, Present, Correct]
        );
    }

    #[test]
    fn test_duplicate_in_guess_single_in_target() {
        assert_eq!(
            evaluate_guess("speed", "apple"),
            [Absent, Correct, Present, Absent, Absent]
        );
    }

    #[test]
    fn test_exact_match_blocks_earlier_duplicate() {
        assert_eq!(
            evaluate_guess("eerie", "crane"),
            [Absent, Absent, Present, Absent, Correct]
        );
    }

    #[test]
    fn test_all_same_letter() {
        assert_eq!(
            evaluate_guess("ppppp", "apple"),
            [Absent, Correct, Correct, Absent, Absent]
        );
    }

    #[test]
    fn test_multiple_misplaced_duplicates() {
        assert_eq!(
            evaluate_guess("peeps", "apple"),
            [Present, Present, Absent, Present, Absent]
        );
    }

    // --- validate_guess tests ---

    #[test]
    fn test_valid_lowercase() {
        assert_eq!(validate_guess("crane"), Ok(String::from("crane")));
    }

    #[test]
    fn test_valid_uppercase_with_whitespace() {
        assert_eq!(validate_guess("  CRANE\n"), Ok(String::from("crane")));
    }

    #[test]
    fn test_too_short() {
        assert!(validate_guess("cat").is_err());
    }

    #[test]
    fn test_too_long() {
        assert!(validate_guess("apples").is_err());
    }

    #[test]
    fn test_empty_or_whitespace() {
        assert!(validate_guess("   \n").is_err());
    }

    #[test]
    fn test_non_alphabetic() {
        assert!(validate_guess("cr4ne").is_err());
        assert!(validate_guess("cran!").is_err());
    }

    #[test]
    fn test_wrong_word() {
        assert!(validate_guess("zzzzz").is_err());
        assert!(validate_guess("zxyyx").is_err());
    }
}
