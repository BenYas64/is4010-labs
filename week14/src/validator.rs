// Week 14: validator.rs
//
// Implement password strength validation.
// The tests at the bottom verify your implementations.

#![allow(dead_code)]
use std::fmt;

/// Describes how strong a password is.
#[derive(Debug, PartialEq)]
pub enum PasswordStrength {
    Weak,
    Medium,
    Strong,
    VeryStrong,
}

impl fmt::Display for PasswordStrength {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            PasswordStrength::Weak => "Weak",
            PasswordStrength::Medium => "Medium",
            PasswordStrength::Strong => "Strong",
            PasswordStrength::VeryStrong => "Very strong",
        };
        write!(f, "{}", label)
    }
}

/// Rates the strength of `password` using these rules:
///
/// Start with score 0, add points for each criterion met:
///   +1  length ≥ 8
///   +1  length ≥ 12
///   +1  length ≥ 16
///   +1  contains at least one lowercase letter
///   +1  contains at least one uppercase letter
///   +1  contains at least one digit
///   +1  contains at least one symbol (non-alphanumeric character)
///
/// Map score to strength:
///   0–2 → Weak
///   3–4 → Medium
///   5–6 → Strong
///   7   → VeryStrong
pub fn validate_strength(password: &str) -> PasswordStrength {
    let length = password.chars().count();
    let classes = CharClasses::of(password);

    // One point for each rule the password meets.
    let rules = [
        length >= 8,
        length >= 12,
        length >= 16,
        classes.lower,
        classes.upper,
        classes.digit,
        classes.symbol,
    ];
    let score = rules.iter().filter(|&&met| met).count();

    match score {
        0..=2 => PasswordStrength::Weak,
        3..=4 => PasswordStrength::Medium,
        5..=6 => PasswordStrength::Strong,
        _ => PasswordStrength::VeryStrong,
    }
}

/// Returns `true` if `password` matches a common weak pattern.
///
/// Check for these patterns (case-insensitive):
///   - All characters are the same (e.g. "aaaa", "1111")
///   - The password is one of the 10 common passwords listed in COMMON_PASSWORDS
pub fn check_common_patterns(password: &str) -> bool {
    // Lowercase once so both checks ignore case ("PASSWORD" == "password").
    let lower = password.to_lowercase();

    let mut chars = lower.chars();
    let all_same = match chars.next() {
        Some(first) => chars.all(|c| c == first),
        None => false, // an empty string isn't a "repeated character" pattern
    };

    all_same || COMMON_PASSWORDS.contains(&lower.as_str())
}

/// Estimates the Shannon entropy of `password` in bits.
///
/// Entropy = length × log₂(charset_size)
///
/// Determine charset_size by which character classes are present:
///   lowercase only          → 26
///   + uppercase             → 52
///   + digits                → 62
///   + any non-alphanumeric  → 94
///
/// Use `f64::log2(charset_size as f64) * length as f64`.
pub fn calculate_entropy(password: &str) -> f64 {
    // log2(0) is -infinity, so an empty password needs its own answer.
    if password.is_empty() {
        return 0.0;
    }

    // Each class present adds its size: 26 + 26 + 10 + 32 = 94.
    let classes = CharClasses::of(password);
    let mut charset_size = 0;
    if classes.lower {
        charset_size += 26;
    }
    if classes.upper {
        charset_size += 26;
    }
    if classes.digit {
        charset_size += 10;
    }
    if classes.symbol {
        charset_size += 32;
    }

    let length = password.chars().count();
    f64::log2(charset_size as f64) * length as f64
}

/// Which kinds of characters appear in a password.
/// Shared by `validate_strength` and `calculate_entropy` so they agree.
struct CharClasses {
    lower: bool,
    upper: bool,
    digit: bool,
    symbol: bool,
}

impl CharClasses {
    fn of(password: &str) -> Self {
        CharClasses {
            lower: password.chars().any(|c| c.is_ascii_lowercase()),
            upper: password.chars().any(|c| c.is_ascii_uppercase()),
            digit: password.chars().any(|c| c.is_ascii_digit()),
            // Anything that isn't a letter or digit counts as a symbol.
            symbol: password.chars().any(|c| !c.is_ascii_alphanumeric()),
        }
    }
}

/// Ten common passwords to flag as weak patterns.
pub const COMMON_PASSWORDS: &[&str] = &[
    "password",
    "123456",
    "password123",
    "qwerty",
    "letmein",
    "iloveyou",
    "admin",
    "welcome",
    "monkey",
    "dragon",
];

// ============================================================================
// TESTS: DO NOT MODIFY
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    // --- validate_strength ---

    #[test]
    fn test_strength_weak_short() {
        // "hi": length 2, no upper, has lower, no digit, no symbol → score ~1
        assert_eq!(validate_strength("hi"), PasswordStrength::Weak);
    }

    #[test]
    fn test_strength_medium() {
        // "Password": length 8 (+1), has lower (+1), has upper (+1), no digit, no symbol → score 3
        assert_eq!(validate_strength("Password"), PasswordStrength::Medium);
    }

    #[test]
    fn test_strength_strong() {
        // "Password1": length 8 (+1), lower (+1), upper (+1), digit (+1), no symbol → score 4…
        // "Password1!": length 10 (+1 for ≥8), lower (+1), upper (+1), digit (+1), symbol (+1) → score 5
        assert_eq!(validate_strength("Password1!"), PasswordStrength::Strong);
    }

    #[test]
    fn test_strength_very_strong() {
        // All 7 criteria met
        assert_eq!(
            validate_strength("MyStr0ng!Pass2024"),
            PasswordStrength::VeryStrong
        );
    }

    #[test]
    fn test_strength_display() {
        assert_eq!(format!("{}", PasswordStrength::Weak), "Weak");
        assert_eq!(format!("{}", PasswordStrength::Medium), "Medium");
        assert_eq!(format!("{}", PasswordStrength::Strong), "Strong");
        assert_eq!(format!("{}", PasswordStrength::VeryStrong), "Very strong");
    }

    // --- check_common_patterns ---

    #[test]
    fn test_common_password_detected() {
        assert!(check_common_patterns("password"));
        assert!(check_common_patterns("123456"));
        assert!(check_common_patterns("PASSWORD")); // case-insensitive
    }

    #[test]
    fn test_all_same_char_detected() {
        assert!(check_common_patterns("aaaa"));
        assert!(check_common_patterns("1111"));
        assert!(check_common_patterns("ZZZZ"));
    }

    #[test]
    fn test_unique_password_not_flagged() {
        assert!(!check_common_patterns("X7#kP2@mQ9"));
    }

    // --- calculate_entropy ---

    #[test]
    fn test_entropy_lowercase_only() {
        // charset = 26, length = 4 → 4 * log2(26) ≈ 18.8
        let e = calculate_entropy("abcd");
        assert!((e - 4.0 * f64::log2(26.0)).abs() < 1e-9);
    }

    #[test]
    fn test_entropy_mixed_case() {
        // charset = 52 (lower + upper), length = 4
        let e = calculate_entropy("abCD");
        assert!((e - 4.0 * f64::log2(52.0)).abs() < 1e-9);
    }

    #[test]
    fn test_entropy_alphanumeric() {
        // charset = 62 (lower + upper + digits), length = 4
        let e = calculate_entropy("aB3d");
        assert!((e - 4.0 * f64::log2(62.0)).abs() < 1e-9);
    }

    #[test]
    fn test_entropy_with_symbols() {
        // charset = 94 (lower + upper + digits + symbols), length = 4
        let e = calculate_entropy("aB3!");
        assert!((e - 4.0 * f64::log2(94.0)).abs() < 1e-9);
    }

    #[test]
    fn test_entropy_empty() {
        assert_eq!(calculate_entropy(""), 0.0);
    }
}
