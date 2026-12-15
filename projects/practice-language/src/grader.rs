use serde::{Deserialize, Serialize};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

use crate::domain::ConjugatedForm;

/// Outcome of grading a user's typed answer against the canonical answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GradeOutcome {
    Correct,
    Incorrect,
}

/// Normalizes an answer string according to the grading specification:
/// - trims leading and trailing whitespace;
/// - collapses internal whitespace runs to a single ASCII space;
/// - folds to lowercase (Unicode-aware);
/// - when `ignore_accents` is true, decomposes via Unicode NFD and strips
///   combining diacritical marks.
pub fn normalize_answer(input: &str, ignore_accents: bool) -> String {
    let collapsed = input.split_whitespace().collect::<Vec<_>>().join(" ");
    let lowered = collapsed.to_lowercase();
    if ignore_accents {
        lowered.nfd().filter(|c| !is_combining_mark(*c)).collect()
    } else {
        lowered.nfc().collect()
    }
}

/// Grades a user's submitted string against the canonical expected form.
pub fn grade_answer(
    expected: &ConjugatedForm,
    submitted: &str,
    ignore_accents: bool,
) -> GradeOutcome {
    let expected_norm = normalize_answer(expected.as_str(), ignore_accents);
    let submitted_norm = normalize_answer(submitted, ignore_accents);
    if expected_norm == submitted_norm {
        GradeOutcome::Correct
    } else {
        GradeOutcome::Incorrect
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(s: &str) -> ConjugatedForm {
        ConjugatedForm::new(s).unwrap()
    }

    #[test]
    fn strict_grading_distinguishes_accents() {
        let expected = form("falámos");
        assert_eq!(
            grade_answer(&expected, "falámos", false),
            GradeOutcome::Correct
        );
        assert_eq!(
            grade_answer(&expected, "falamos", false),
            GradeOutcome::Incorrect
        );
    }

    #[test]
    fn ignore_accents_accepts_unaccented_portuguese_and_spanish() {
        assert_eq!(
            grade_answer(&form("falámos"), "falamos", true),
            GradeOutcome::Correct
        );
        assert_eq!(
            grade_answer(&form("estás durmiendo"), "estas durmiendo", true),
            GradeOutcome::Correct
        );
        assert_eq!(
            grade_answer(&form("levántate"), "levantate", true),
            GradeOutcome::Correct
        );
        assert_eq!(
            grade_answer(&form("conheço"), "conheco", true),
            GradeOutcome::Correct
        );
        assert_eq!(
            grade_answer(&form("sueño"), "sueno", true),
            GradeOutcome::Correct
        );
    }

    #[test]
    fn grading_trims_and_normalizes_whitespace_and_case() {
        assert_eq!(
            grade_answer(&form("estoy hablando"), "  ESTOY   hablando \t", false),
            GradeOutcome::Correct
        );
        assert_eq!(
            grade_answer(
                &form("Falámos".to_lowercase().as_str()),
                "  FALÁMOS ",
                false
            ),
            GradeOutcome::Correct
        );
        assert_eq!(
            grade_answer(&form("me levanto"), "me   levanto", false),
            GradeOutcome::Correct
        );
    }

    #[test]
    fn grading_handles_decomposed_unicode_equivalently_in_strict_mode() {
        // "fala\u{0301}mos" is NFD for "falámos".
        assert_eq!(
            grade_answer(&form("falámos"), "fala\u{0301}mos", false),
            GradeOutcome::Correct
        );
    }

    #[test]
    fn reflexive_pronoun_is_required() {
        assert_eq!(
            grade_answer(&form("levanto-me"), "levanto", false),
            GradeOutcome::Incorrect
        );
        assert_eq!(
            grade_answer(&form("levanto-me"), "levanto-me", false),
            GradeOutcome::Correct
        );
        assert_eq!(
            grade_answer(&form("me levanto"), "levanto", false),
            GradeOutcome::Incorrect
        );
    }
}
