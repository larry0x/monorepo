use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::domain::{
    CategorySelection, CefrLevel, ConjugatedForm, Infinitive, Language, PersonNumber, QuestionId,
    QuestionMode, Seed, SessionLength, TenseMood, VerbCategory,
};
use crate::grader::{GradeOutcome, grade_answer};
use crate::prng::Xoshiro256PlusPlus;

/// A single question loaded from the database (or constructed in tests) ready
/// for filtering, deterministic selection, and grading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestionRecord {
    pub id: QuestionId,
    pub language: Language,
    pub infinitive: Infinitive,
    pub tense: TenseMood,
    pub person: PersonNumber,
    pub category: VerbCategory,
    pub mode: QuestionMode,
    pub cefr_level: CefrLevel,
    pub sentence_before: Option<String>,
    pub sentence_after: Option<String>,
    pub expected_answer: ConjugatedForm,
    pub active: bool,
}

/// Validated quiz session configuration options.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuizOptions {
    language: Language,
    mode: QuestionMode,
    categories: CategorySelection,
    cefr_max: CefrLevel,
    length: SessionLength,
    ignore_accents: bool,
    seed: Seed,
}

impl QuizOptions {
    pub fn new(
        language: Language,
        mode: QuestionMode,
        categories: CategorySelection,
        cefr_max: CefrLevel,
        length: SessionLength,
        ignore_accents: bool,
        seed: Seed,
    ) -> Result<Self, QuizError> {
        if categories.language() != language {
            return Err(QuizError::LanguageCategoryMismatch {
                expected: language,
                actual: categories.language(),
            });
        }
        Ok(Self {
            language,
            mode,
            categories,
            cefr_max,
            length,
            ignore_accents,
            seed,
        })
    }

    pub const fn language(&self) -> Language {
        self.language
    }

    pub const fn mode(&self) -> QuestionMode {
        self.mode
    }

    pub const fn categories(&self) -> CategorySelection {
        self.categories
    }

    pub const fn cefr_max(&self) -> CefrLevel {
        self.cefr_max
    }

    pub const fn length(&self) -> SessionLength {
        self.length
    }

    pub const fn ignore_accents(&self) -> bool {
        self.ignore_accents
    }

    pub const fn seed(&self) -> Seed {
        self.seed
    }
}

/// Errors raised by the pure-function quiz generator and session grader.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum QuizError {
    #[error("category selection belongs to {actual:?}, not requested language {expected:?}")]
    LanguageCategoryMismatch {
        expected: Language,
        actual: Language,
    },
    #[error(
        "not enough matching questions to start quiz: found {available}, requested {requested}"
    )]
    InsufficientQuestions { available: usize, requested: usize },
    #[error("submitted {submitted} answers for a quiz with {expected} questions")]
    AnswerCountMismatch { expected: usize, submitted: usize },
    #[error(
        "submitted answer at index {index} has question id {}, expected {}",
        submitted.get(),
        expected.get()
    )]
    QuestionSequenceMismatch {
        index: usize,
        expected: QuestionId,
        submitted: QuestionId,
    },
}

/// A deterministic, duplicate-free ordered sequence of questions for a session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeneratedQuiz {
    pub options: QuizOptions,
    pub questions: Vec<QuestionRecord>,
}

/// Pure-function quiz generator: filters `pool` according to `options`, sorts
/// eligible questions canonically by `QuestionId`, verifies at least
/// `options.length().count()` questions exist, and draws a duplicate-free
/// sequence determined solely by `(options, seed)` via partial Fisher-Yates
/// shuffling with [`Xoshiro256PlusPlus`].
pub fn generate_quiz(
    pool: &[QuestionRecord],
    options: &QuizOptions,
) -> Result<GeneratedQuiz, QuizError> {
    let mut seen_ids = HashSet::new();
    let mut eligible: Vec<QuestionRecord> = pool
        .iter()
        .filter(|q| {
            q.active
                && q.language == options.language
                && q.mode == options.mode
                && q.cefr_level.is_within(options.cefr_max)
                && options.categories.contains(q.tense, q.category)
                && seen_ids.insert(q.id)
        })
        .cloned()
        .collect();

    eligible.sort_by_key(|q| q.id);

    let requested = options.length.count();
    if eligible.len() < requested {
        return Err(QuizError::InsufficientQuestions {
            available: eligible.len(),
            requested,
        });
    }

    let mut rng = Xoshiro256PlusPlus::from_seed(options.seed.get());
    let total = eligible.len();
    for i in 0..requested {
        let offset = rng.next_bounded((total - i) as u64) as usize;
        eligible.swap(i, i + offset);
    }
    eligible.truncate(requested);

    Ok(GeneratedQuiz {
        options: options.clone(),
        questions: eligible,
    })
}

/// A single submitted answer from a quiz session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubmittedAnswer {
    pub question_id: QuestionId,
    pub answer: String,
}

/// Result of grading one question in a quiz session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GradedAnswer {
    pub question_id: QuestionId,
    pub infinitive: Infinitive,
    pub tense: TenseMood,
    pub tense_label: &'static str,
    pub person: PersonNumber,
    pub person_pronoun: Option<&'static str>,
    pub person_label: Option<&'static str>,
    pub category: VerbCategory,
    pub cefr_level: CefrLevel,
    pub sentence_before: Option<String>,
    pub sentence_after: Option<String>,
    pub expected_answer: ConjugatedForm,
    pub submitted_answer: String,
    pub outcome: GradeOutcome,
}

/// Complete grading summary for a finished quiz session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SessionSummary {
    pub seed: Seed,
    pub language: Language,
    pub mode: QuestionMode,
    pub cefr_max: CefrLevel,
    pub ignore_accents: bool,
    pub selected_categories_mask: u64,
    pub total: usize,
    pub correct: usize,
    pub incorrect: usize,
    pub results: Vec<GradedAnswer>,
}

/// Pure-function grader for a single question (used for immediate per-question
/// feedback and inside [`grade_session`]).
pub fn grade_single_question(
    question: &QuestionRecord,
    submitted_answer: &str,
    ignore_accents: bool,
) -> GradedAnswer {
    let outcome = grade_answer(&question.expected_answer, submitted_answer, ignore_accents);
    let prompt = question.person.prompt(question.tense);
    GradedAnswer {
        question_id: question.id,
        infinitive: question.infinitive.clone(),
        tense: question.tense,
        tense_label: question.tense.native_name(),
        person: question.person,
        person_pronoun: prompt.map(|p| p.pronoun),
        person_label: prompt.map(|p| p.grammatical_label),
        category: question.category,
        cefr_level: question.cefr_level,
        sentence_before: question.sentence_before.clone(),
        sentence_after: question.sentence_after.clone(),
        expected_answer: question.expected_answer.clone(),
        submitted_answer: submitted_answer.to_owned(),
        outcome,
    }
}

/// Pure-function session grader: verifies that `answers` matches the exact
/// ordered sequence of questions in `quiz`, grades every answer, and returns
/// the aggregate [`SessionSummary`].
pub fn grade_session(
    quiz: &GeneratedQuiz,
    answers: &[SubmittedAnswer],
) -> Result<SessionSummary, QuizError> {
    if answers.len() != quiz.questions.len() {
        return Err(QuizError::AnswerCountMismatch {
            expected: quiz.questions.len(),
            submitted: answers.len(),
        });
    }

    let mut results = Vec::with_capacity(quiz.questions.len());
    let mut correct = 0usize;
    let mut incorrect = 0usize;

    for (index, (question, submitted)) in quiz.questions.iter().zip(answers.iter()).enumerate() {
        if submitted.question_id != question.id {
            return Err(QuizError::QuestionSequenceMismatch {
                index,
                expected: question.id,
                submitted: submitted.question_id,
            });
        }
        let graded =
            grade_single_question(question, &submitted.answer, quiz.options.ignore_accents);
        match graded.outcome {
            GradeOutcome::Correct => correct += 1,
            GradeOutcome::Incorrect => incorrect += 1,
        }
        results.push(graded);
    }

    Ok(SessionSummary {
        seed: quiz.options.seed,
        language: quiz.options.language,
        mode: quiz.options.mode,
        cefr_max: quiz.options.cefr_max,
        ignore_accents: quiz.options.ignore_accents,
        selected_categories_mask: quiz.options.categories.mask(),
        total: results.len(),
        correct,
        incorrect,
        results,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::CategoryCell;

    #[allow(clippy::too_many_arguments)]
    fn make_question(
        id: i64,
        language: Language,
        infinitive: &str,
        tense: TenseMood,
        person: PersonNumber,
        category: VerbCategory,
        mode: QuestionMode,
        cefr_level: CefrLevel,
        expected: &str,
        active: bool,
    ) -> QuestionRecord {
        QuestionRecord {
            id: QuestionId::new(id).unwrap(),
            language,
            infinitive: Infinitive::new(infinitive).unwrap(),
            tense,
            person,
            category,
            mode,
            cefr_level,
            sentence_before: (mode == QuestionMode::WithContext).then(|| "Ontem eu ".into()),
            sentence_after: (mode == QuestionMode::WithContext).then(|| " em casa.".into()),
            expected_answer: ConjugatedForm::new(expected).unwrap(),
            active,
        }
    }

    fn build_pool(
        count: i64,
        cefr_level: CefrLevel,
        category: VerbCategory,
    ) -> Vec<QuestionRecord> {
        (1..=count)
            .map(|i| {
                make_question(
                    i,
                    Language::PortuguesePt,
                    "falar",
                    TenseMood::PtPreteritoPerfeitoSimples,
                    PersonNumber::FirstPlural,
                    category,
                    QuestionMode::WithoutContext,
                    cefr_level,
                    "falámos",
                    true,
                )
            })
            .collect()
    }

    #[test]
    fn seed_determinism_is_independent_of_pool_order_and_produces_no_duplicates() {
        let pool = build_pool(60, CefrLevel::A1, VerbCategory::RegularAr);
        let mut reversed_pool = pool.clone();
        reversed_pool.reverse();

        let categories = CategorySelection::new(
            Language::PortuguesePt,
            &[CategoryCell {
                tense: TenseMood::PtPreteritoPerfeitoSimples,
                category: VerbCategory::RegularAr,
            }],
        )
        .unwrap();

        let opts_a = QuizOptions::new(
            Language::PortuguesePt,
            QuestionMode::WithoutContext,
            categories,
            CefrLevel::A1,
            SessionLength::Short,
            false,
            Seed::from_u64(12345),
        )
        .unwrap();
        let opts_b = QuizOptions::new(
            Language::PortuguesePt,
            QuestionMode::WithoutContext,
            categories,
            CefrLevel::A1,
            SessionLength::Short,
            false,
            Seed::from_u64(12346),
        )
        .unwrap();

        let quiz1 = generate_quiz(&pool, &opts_a).unwrap();
        let quiz2 = generate_quiz(&reversed_pool, &opts_a).unwrap();
        let quiz3 = generate_quiz(&pool, &opts_b).unwrap();

        let ids1: Vec<i64> = quiz1.questions.iter().map(|q| q.id.get()).collect();
        let ids2: Vec<i64> = quiz2.questions.iter().map(|q| q.id.get()).collect();
        let ids3: Vec<i64> = quiz3.questions.iter().map(|q| q.id.get()).collect();

        assert_eq!(ids1.len(), 20);
        assert_eq!(ids1, ids2);
        assert_ne!(ids1, ids3);

        let unique: HashSet<i64> = ids1.iter().copied().collect();
        assert_eq!(unique.len(), 20);
    }

    #[test]
    fn refuses_when_fewer_questions_match_than_requested_length() {
        let pool = build_pool(19, CefrLevel::A1, VerbCategory::RegularAr);
        let options = QuizOptions::new(
            Language::PortuguesePt,
            QuestionMode::WithoutContext,
            CategorySelection::all_for(Language::PortuguesePt),
            CefrLevel::A1,
            SessionLength::Short,
            false,
            Seed::from_u64(1),
        )
        .unwrap();

        assert_eq!(
            generate_quiz(&pool, &options),
            Err(QuizError::InsufficientQuestions {
                available: 19,
                requested: 20,
            })
        );
    }

    #[test]
    fn cumulative_cefr_filtering_excludes_higher_levels_and_includes_lower_levels() {
        let mut pool = build_pool(12, CefrLevel::A1, VerbCategory::RegularAr);
        for i in 13..=25 {
            pool.push(make_question(
                i,
                Language::PortuguesePt,
                "alugar",
                TenseMood::PtPreteritoPerfeitoSimples,
                PersonNumber::FirstPlural,
                VerbCategory::RegularAr,
                QuestionMode::WithoutContext,
                CefrLevel::A2,
                "alugámos",
                true,
            ));
        }

        let a1_opts = QuizOptions::new(
            Language::PortuguesePt,
            QuestionMode::WithoutContext,
            CategorySelection::all_for(Language::PortuguesePt),
            CefrLevel::A1,
            SessionLength::Short,
            false,
            Seed::from_u64(7),
        )
        .unwrap();
        // Only 12 A1 questions exist -> must refuse a 20-question A1 quiz.
        assert_eq!(
            generate_quiz(&pool, &a1_opts),
            Err(QuizError::InsufficientQuestions {
                available: 12,
                requested: 20,
            })
        );

        let a2_opts = QuizOptions::new(
            Language::PortuguesePt,
            QuestionMode::WithoutContext,
            CategorySelection::all_for(Language::PortuguesePt),
            CefrLevel::A2,
            SessionLength::Short,
            false,
            Seed::from_u64(7),
        )
        .unwrap();
        // A2 ceiling includes both 12 A1 and 13 A2 questions (25 total) -> succeeds.
        let quiz = generate_quiz(&pool, &a2_opts).unwrap();
        assert_eq!(quiz.questions.len(), 20);
        assert!(quiz.questions.iter().any(|q| q.cefr_level == CefrLevel::A1));
        assert!(quiz.questions.iter().any(|q| q.cefr_level == CefrLevel::A2));
    }

    #[test]
    fn slot_level_category_filtering_distinguishes_paguei_from_pagaste() {
        // 20 recurring-irregular slots (`paguei`) and 20 regular-ar slots (`pagaste`),
        // plus 1 inactive recurring-irregular slot that must be ignored.
        let mut pool = Vec::new();
        for i in 1..=20 {
            pool.push(make_question(
                i,
                Language::PortuguesePt,
                "pagar",
                TenseMood::PtPreteritoPerfeitoSimples,
                PersonNumber::FirstSingular,
                VerbCategory::RecurringIrregular,
                QuestionMode::WithoutContext,
                CefrLevel::A1,
                "paguei",
                true,
            ));
        }
        for i in 21..=40 {
            pool.push(make_question(
                i,
                Language::PortuguesePt,
                "pagar",
                TenseMood::PtPreteritoPerfeitoSimples,
                PersonNumber::SecondSingular,
                VerbCategory::RegularAr,
                QuestionMode::WithoutContext,
                CefrLevel::A1,
                "pagaste",
                true,
            ));
        }
        pool.push(make_question(
            41,
            Language::PortuguesePt,
            "chegar",
            TenseMood::PtPreteritoPerfeitoSimples,
            PersonNumber::FirstSingular,
            VerbCategory::RecurringIrregular,
            QuestionMode::WithoutContext,
            CefrLevel::A1,
            "cheguei",
            false,
        ));

        let recurring_only = CategorySelection::new(
            Language::PortuguesePt,
            &[CategoryCell {
                tense: TenseMood::PtPreteritoPerfeitoSimples,
                category: VerbCategory::RecurringIrregular,
            }],
        )
        .unwrap();

        let opts = QuizOptions::new(
            Language::PortuguesePt,
            QuestionMode::WithoutContext,
            recurring_only,
            CefrLevel::A1,
            SessionLength::Short,
            false,
            Seed::from_u64(99),
        )
        .unwrap();

        let quiz = generate_quiz(&pool, &opts).unwrap();
        assert_eq!(quiz.questions.len(), 20);
        assert!(
            quiz.questions
                .iter()
                .all(|q| q.expected_answer.as_str() == "paguei" && q.active)
        );
    }

    #[test]
    fn grade_session_computes_scores_and_validates_question_sequence() {
        let pool = build_pool(25, CefrLevel::A1, VerbCategory::RegularAr);
        let strict_opts = QuizOptions::new(
            Language::PortuguesePt,
            QuestionMode::WithoutContext,
            CategorySelection::all_for(Language::PortuguesePt),
            CefrLevel::A1,
            SessionLength::Short,
            false,
            Seed::from_u64(5),
        )
        .unwrap();
        let quiz = generate_quiz(&pool, &strict_opts).unwrap();

        // 15 exact answers ("falámos"), 5 unaccented ("falamos") -> 15/20 in strict mode.
        let answers: Vec<SubmittedAnswer> = quiz
            .questions
            .iter()
            .enumerate()
            .map(|(idx, q)| SubmittedAnswer {
                question_id: q.id,
                answer: if idx < 15 {
                    "  FALÁMOS ".into()
                } else {
                    "falamos".into()
                },
            })
            .collect();

        let summary = grade_session(&quiz, &answers).unwrap();
        assert_eq!(summary.total, 20);
        assert_eq!(summary.correct, 15);
        assert_eq!(summary.incorrect, 5);
        assert_eq!(summary.seed, Seed::from_u64(5));

        // Same answers with ignore_accents = true -> 20/20.
        let lenient_opts = QuizOptions::new(
            Language::PortuguesePt,
            QuestionMode::WithoutContext,
            CategorySelection::all_for(Language::PortuguesePt),
            CefrLevel::A1,
            SessionLength::Short,
            true,
            Seed::from_u64(5),
        )
        .unwrap();
        let lenient_quiz = generate_quiz(&pool, &lenient_opts).unwrap();
        let lenient_summary = grade_session(&lenient_quiz, &answers).unwrap();
        assert_eq!(lenient_summary.correct, 20);
        assert_eq!(lenient_summary.incorrect, 0);

        // Wrong answer count is rejected.
        assert_eq!(
            grade_session(&quiz, &answers[..19]),
            Err(QuizError::AnswerCountMismatch {
                expected: 20,
                submitted: 19,
            })
        );

        // Swapped question IDs are rejected.
        let mut swapped = answers.clone();
        swapped.swap(0, 1);
        assert!(matches!(
            grade_session(&quiz, &swapped),
            Err(QuizError::QuestionSequenceMismatch { index: 0, .. })
        ));
    }
}
