use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, Row, params};
use thiserror::Error;

use crate::context::VerifiedContextQuestion;
use crate::domain::{
    CefrLevel, ConjugatedForm, ConjugationId, DomainError, Infinitive, Language, PersonNumber,
    QuestionId, QuestionMode, StemGroup, TenseMood, VerbCategory, VerbId,
};
use crate::migrations::{self, MigrationError};
use crate::morphology::GeneratedVerb;
use crate::quiz::QuestionRecord;

/// Errors raised by database operations.
#[derive(Debug, Error)]
pub enum DbError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("migration error: {0}")]
    Migration(#[from] MigrationError),
    #[error("domain error: {0}")]
    Domain(#[from] DomainError),
    #[error("conjugation not found in database for {language:?} {infinitive} {tense:?} {person:?}")]
    MissingConjugation {
        language: Language,
        infinitive: String,
        tense: TenseMood,
        person: PersonNumber,
    },
}

/// Row counts of the reference tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReferenceCounts {
    pub verbs: usize,
    pub conjugations: usize,
    pub without_context_questions: usize,
    pub with_context_questions: usize,
}

/// Embedded SQLite database wrapper.
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Opens (or creates) a SQLite database at `path`, enables WAL mode and
    /// foreign keys, and runs pending migrations.
    pub fn open(path: &Path) -> Result<Self, DbError> {
        let mut conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )?;
        migrations::migrate(&mut conn)?;
        Ok(Self { conn })
    }

    /// Opens an in-memory SQLite database with foreign keys enabled and runs
    /// pending migrations.
    pub fn open_in_memory() -> Result<Self, DbError> {
        let mut conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        migrations::migrate(&mut conn)?;
        Ok(Self { conn })
    }

    /// Idempotently seeds `verbs`, `conjugations`, and deterministic
    /// without-context `questions` inside a single transaction.
    ///
    /// Existing questions preserve their `active` status when still present in
    /// `verbs`; previously seeded without-context questions omitted from
    /// `verbs` are marked `active = 0` rather than deleted so historical
    /// references remain intact.
    pub fn seed_ground_truth(
        &mut self,
        verbs: &[GeneratedVerb],
    ) -> Result<ReferenceCounts, DbError> {
        let tx = self.conn.transaction()?;
        tx.execute_batch(
            "CREATE TEMP TABLE IF NOT EXISTS _seeded_conjugations (id INTEGER PRIMARY KEY);
             DELETE FROM temp._seeded_conjugations;",
        )?;

        {
            let mut upsert_verb = tx.prepare(
                "INSERT INTO verbs (language_id, infinitive, cefr_level, stem_group, is_reflexive)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(language_id, infinitive) DO UPDATE SET
                     cefr_level   = excluded.cefr_level,
                     stem_group   = excluded.stem_group,
                     is_reflexive = excluded.is_reflexive
                 RETURNING id",
            )?;

            let mut upsert_conj = tx.prepare(
                "INSERT INTO conjugations (verb_id, tense_mood_id, person_number_id, verb_category_id, form)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(verb_id, tense_mood_id, person_number_id) DO UPDATE SET
                     verb_category_id = excluded.verb_category_id,
                     form             = excluded.form
                 RETURNING id",
            )?;

            let mut upsert_question = tx.prepare(
                "INSERT INTO questions (conjugation_id, mode, cefr_level, active)
                 VALUES (?1, 0, ?2, 1)
                 ON CONFLICT(conjugation_id) WHERE mode = 0 DO UPDATE SET
                     cefr_level = excluded.cefr_level",
            )?;

            let mut record_seen =
                tx.prepare("INSERT OR IGNORE INTO temp._seeded_conjugations (id) VALUES (?1)")?;

            for verb in verbs {
                let verb_id: i64 = upsert_verb.query_row(
                    params![
                        verb.language.id(),
                        verb.infinitive.as_str(),
                        verb.cefr_level.id(),
                        verb.stem_group.id(),
                        i64::from(verb.is_reflexive),
                    ],
                    |row| row.get(0),
                )?;

                for conj in &verb.conjugations {
                    if conj.tense.language() != verb.language {
                        return Err(DbError::Domain(DomainError::TenseLanguageMismatch {
                            language: verb.language,
                            tense: conj.tense,
                        }));
                    }
                    let conj_id: i64 = upsert_conj.query_row(
                        params![
                            verb_id,
                            conj.tense.id(),
                            conj.person.id(),
                            conj.category.id(),
                            conj.form.as_str(),
                        ],
                        |row| row.get(0),
                    )?;
                    upsert_question.execute(params![conj_id, verb.cefr_level.id()])?;
                    record_seen.execute(params![conj_id])?;
                }
            }
        }

        tx.execute(
            "UPDATE questions
             SET active = 0
             WHERE mode = 0
               AND active = 1
               AND conjugation_id NOT IN (SELECT id FROM temp._seeded_conjugations)",
            [],
        )?;
        tx.execute_batch("DROP TABLE temp._seeded_conjugations;")?;

        tx.commit()?;
        self.reference_counts()
    }

    /// Idempotently seeds verified with-context questions (`mode = 1`) inside a
    /// single transaction.
    ///
    /// Existing questions preserve their `active` status when still present in
    /// `questions`; previously seeded with-context questions omitted from
    /// `questions` are marked `active = 0` rather than deleted so historical
    /// references remain intact.
    pub fn seed_context_questions(
        &mut self,
        questions: &[VerifiedContextQuestion],
    ) -> Result<ReferenceCounts, DbError> {
        let tx = self.conn.transaction()?;
        tx.execute_batch(
            "CREATE TEMP TABLE IF NOT EXISTS _seeded_context_questions (id INTEGER PRIMARY KEY);
             DELETE FROM temp._seeded_context_questions;",
        )?;

        {
            let mut lookup_conj = tx.prepare(
                "SELECT c.id
                 FROM conjugations c
                 JOIN verbs v ON v.id = c.verb_id
                 WHERE v.language_id = ?1
                   AND v.infinitive = ?2
                   AND c.tense_mood_id = ?3
                   AND c.person_number_id = ?4",
            )?;

            let mut upsert_question = tx.prepare(
                "INSERT INTO questions (
                     conjugation_id, mode, cefr_level,
                     sentence_before, sentence_after, answer_override, active
                 )
                 VALUES (?1, 1, ?2, ?3, ?4, ?5, 1)
                 ON CONFLICT(conjugation_id, sentence_before, sentence_after) WHERE mode = 1
                 DO UPDATE SET
                     cefr_level      = excluded.cefr_level,
                     answer_override = excluded.answer_override
                 RETURNING id",
            )?;

            let mut record_seen = tx
                .prepare("INSERT OR IGNORE INTO temp._seeded_context_questions (id) VALUES (?1)")?;

            for q in questions {
                let conj_id: i64 = lookup_conj
                    .query_row(
                        params![
                            q.language.id(),
                            q.infinitive.as_str(),
                            q.tense.id(),
                            q.person.id(),
                        ],
                        |r| r.get(0),
                    )
                    .optional()?
                    .ok_or_else(|| DbError::MissingConjugation {
                        language: q.language,
                        infinitive: q.infinitive.as_str().to_owned(),
                        tense: q.tense,
                        person: q.person,
                    })?;

                let q_id: i64 = upsert_question.query_row(
                    params![
                        conj_id,
                        q.cefr_level.id(),
                        q.sentence_before.as_str(),
                        q.sentence_after.as_str(),
                        q.answer_override.as_ref().map(ConjugatedForm::as_str),
                    ],
                    |r| r.get(0),
                )?;
                record_seen.execute(params![q_id])?;
            }
        }

        tx.execute(
            "UPDATE questions
             SET active = 0
             WHERE mode = 1
               AND active = 1
               AND id NOT IN (SELECT id FROM temp._seeded_context_questions)",
            [],
        )?;
        tx.execute_batch("DROP TABLE temp._seeded_context_questions;")?;

        tx.commit()?;
        self.reference_counts()
    }

    /// Returns total row counts for the reference tables.
    pub fn reference_counts(&self) -> Result<ReferenceCounts, DbError> {
        let count = |sql: &str| -> Result<usize, DbError> {
            let n: i64 = self.conn.query_row(sql, [], |r| r.get(0))?;
            Ok(usize::try_from(n).unwrap_or(0))
        };
        Ok(ReferenceCounts {
            verbs: count("SELECT COUNT(*) FROM verbs")?,
            conjugations: count("SELECT COUNT(*) FROM conjugations")?,
            without_context_questions: count(
                "SELECT COUNT(*) FROM questions WHERE mode = 0 AND active = 1",
            )?,
            with_context_questions: count(
                "SELECT COUNT(*) FROM questions WHERE mode = 1 AND active = 1",
            )?,
        })
    }

    /// Returns the cumulative number of rows inserted, updated, or deleted on
    /// this SQLite connection since it was opened.
    pub fn total_changes(&self) -> u64 {
        self.conn.total_changes()
    }

    /// Returns true if `PRAGMA foreign_key_check` reports zero violations.
    pub fn foreign_key_check_ok(&self) -> Result<bool, DbError> {
        let mut stmt = self.conn.prepare("PRAGMA foreign_key_check")?;
        let mut rows = stmt.query([])?;
        Ok(rows.next()?.is_none())
    }

    /// Validates that every stored row in `verbs`, `conjugations`, and
    /// `questions` round-trips through the domain constructors without error.
    pub fn verify_domain_integrity(&self) -> Result<(), DbError> {
        {
            let mut stmt = self
                .conn
                .prepare("SELECT id, language_id, infinitive, cefr_level, stem_group FROM verbs")?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let _ = VerbId::new(row.get(0)?)?.get();
                let _ = Language::from_id(row.get(1)?)?;
                let inf: String = row.get(2)?;
                let _ = Infinitive::new(&inf)?;
                let _ = CefrLevel::from_id(row.get(3)?)?;
                let _ = StemGroup::from_id(row.get(4)?)?;
            }
        }
        {
            let mut stmt = self.conn.prepare(
                "SELECT id, verb_id, tense_mood_id, person_number_id, verb_category_id, form
                 FROM conjugations",
            )?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let _ = ConjugationId::new(row.get(0)?)?.get();
                let _ = VerbId::new(row.get(1)?)?.get();
                let _ = TenseMood::from_id(row.get(2)?)?;
                let _ = PersonNumber::from_id(row.get(3)?)?;
                let _ = VerbCategory::from_id(row.get(4)?)?;
                let form: String = row.get(5)?;
                let _ = ConjugatedForm::new(&form)?;
            }
        }
        {
            let mut stmt = self
                .conn
                .prepare("SELECT id, conjugation_id, mode, cefr_level FROM questions")?;
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let _ = QuestionId::new(row.get(0)?)?.get();
                let _ = ConjugationId::new(row.get(1)?)?.get();
                let _ = QuestionMode::from_id(row.get(2)?)?;
                let _ = CefrLevel::from_id(row.get(3)?)?;
            }
        }
        Ok(())
    }

    /// Loads all active questions matching `(language, mode)` with
    /// `cefr_level <= cefr_max`, ordered canonically by `questions.id`.
    ///
    /// Uses `COALESCE(questions.answer_override, conjugations.form)` as the
    /// canonical expected answer so European Portuguese proclisis overrides
    /// are applied transparently. Performs zero database writes.
    pub fn load_active_questions(
        &self,
        language: Language,
        mode: QuestionMode,
        cefr_max: CefrLevel,
    ) -> Result<Vec<QuestionRecord>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT
                 q.id,
                 v.language_id,
                 v.infinitive,
                 c.tense_mood_id,
                 c.person_number_id,
                 c.verb_category_id,
                 q.mode,
                 q.cefr_level,
                 q.sentence_before,
                 q.sentence_after,
                 COALESCE(q.answer_override, c.form) AS expected_answer,
                 q.active
             FROM questions q
             JOIN conjugations c ON c.id = q.conjugation_id
             JOIN verbs v ON v.id = c.verb_id
             WHERE q.active = 1
               AND v.language_id = ?1
               AND q.mode = ?2
               AND q.cefr_level <= ?3
             ORDER BY q.id ASC",
        )?;
        let mut rows = stmt.query(params![language.id(), mode.id(), cefr_max.id()])?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            out.push(row_to_question_record(row)?);
        }
        Ok(out)
    }

    /// Loads a single active question by its [`QuestionId`]. Performs zero
    /// database writes.
    pub fn load_active_question_by_id(
        &self,
        id: QuestionId,
    ) -> Result<Option<QuestionRecord>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT
                 q.id,
                 v.language_id,
                 v.infinitive,
                 c.tense_mood_id,
                 c.person_number_id,
                 c.verb_category_id,
                 q.mode,
                 q.cefr_level,
                 q.sentence_before,
                 q.sentence_after,
                 COALESCE(q.answer_override, c.form) AS expected_answer,
                 q.active
             FROM questions q
             JOIN conjugations c ON c.id = q.conjugation_id
             JOIN verbs v ON v.id = c.verb_id
             WHERE q.id = ?1
               AND q.active = 1",
        )?;
        let mut rows = stmt.query(params![id.get()])?;
        match rows.next()? {
            Some(row) => Ok(Some(row_to_question_record(row)?)),
            None => Ok(None),
        }
    }

    /// Counts active questions per `(TenseMood, VerbCategory)` matrix cell for
    /// `(language, mode)` within the cumulative `cefr_max` ceiling. Performs
    /// zero database writes.
    pub fn count_matrix_availability(
        &self,
        language: Language,
        mode: QuestionMode,
        cefr_max: CefrLevel,
    ) -> Result<BTreeMap<(TenseMood, VerbCategory), usize>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT c.tense_mood_id, c.verb_category_id, COUNT(*)
             FROM questions q
             JOIN conjugations c ON c.id = q.conjugation_id
             JOIN verbs v ON v.id = c.verb_id
             WHERE q.active = 1
               AND v.language_id = ?1
               AND q.mode = ?2
               AND q.cefr_level <= ?3
             GROUP BY c.tense_mood_id, c.verb_category_id",
        )?;
        let mut rows = stmt.query(params![language.id(), mode.id(), cefr_max.id()])?;
        let mut counts = BTreeMap::new();
        while let Some(row) = rows.next()? {
            let tense = TenseMood::from_id(row.get(0)?)?;
            let category = VerbCategory::from_id(row.get(1)?)?;
            let n: i64 = row.get(2)?;
            counts.insert((tense, category), usize::try_from(n).unwrap_or(0));
        }
        Ok(counts)
    }

    /// Looks up a seeded conjugation slot by `(language, infinitive, tense, person)`.
    #[cfg(test)]
    pub fn find_conjugation(
        &self,
        language: Language,
        infinitive: &str,
        tense: TenseMood,
        person: PersonNumber,
    ) -> Result<Option<(VerbCategory, ConjugatedForm)>, DbError> {
        let row: Option<(i64, String)> = self
            .conn
            .query_row(
                "SELECT c.verb_category_id, c.form
                 FROM conjugations c
                 JOIN verbs v ON v.id = c.verb_id
                 WHERE v.language_id = ?1
                   AND v.infinitive = ?2
                   AND c.tense_mood_id = ?3
                   AND c.person_number_id = ?4",
                params![language.id(), infinitive, tense.id(), person.id()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;

        match row {
            Some((cat_id, form_str)) => Ok(Some((
                VerbCategory::from_id(cat_id)?,
                ConjugatedForm::new(&form_str)?,
            ))),
            None => Ok(None),
        }
    }
}

fn row_to_question_record(row: &Row<'_>) -> Result<QuestionRecord, DbError> {
    let id = QuestionId::new(row.get(0)?)?;
    let language = Language::from_id(row.get(1)?)?;
    let inf_str: String = row.get(2)?;
    let infinitive = Infinitive::new(&inf_str)?;
    let tense = TenseMood::from_id(row.get(3)?)?;
    let person = PersonNumber::from_id(row.get(4)?)?;
    let category = VerbCategory::from_id(row.get(5)?)?;
    let mode = QuestionMode::from_id(row.get(6)?)?;
    let cefr_level = CefrLevel::from_id(row.get(7)?)?;
    let sentence_before: Option<String> = row.get(8)?;
    let sentence_after: Option<String> = row.get(9)?;
    let expected_str: String = row.get(10)?;
    let expected_answer = ConjugatedForm::new(&expected_str)?;
    let active_flag: i64 = row.get(11)?;

    Ok(QuestionRecord {
        id,
        language,
        infinitive,
        tense,
        person,
        category,
        mode,
        cefr_level,
        sentence_before,
        sentence_after,
        expected_answer,
        active: active_flag != 0,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::morphology::portuguese::{self, PtPattern, PtVerbSpec};

    fn sample_pt_verb(infinitive: &'static str) -> GeneratedVerb {
        portuguese::generate_verb(PtVerbSpec {
            infinitive,
            cefr_level: CefrLevel::A1,
            is_reflexive: false,
            is_impersonal: false,
            pattern: PtPattern::Regular,
        })
    }

    #[test]
    fn reseeding_preserves_manually_retired_questions() {
        let verbs = vec![sample_pt_verb("falar")];
        let mut db = Database::open_in_memory().unwrap();
        let initial = db.seed_ground_truth(&verbs).unwrap();
        assert!(initial.without_context_questions > 0);

        let retired_id: i64 = db
            .conn
            .query_row(
                "SELECT id FROM questions WHERE mode = 0 ORDER BY id LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        db.conn
            .execute(
                "UPDATE questions SET active = 0 WHERE id = ?1",
                params![retired_id],
            )
            .unwrap();

        let after = db.seed_ground_truth(&verbs).unwrap();
        assert_eq!(
            after.without_context_questions,
            initial.without_context_questions - 1
        );

        let active: i64 = db
            .conn
            .query_row(
                "SELECT active FROM questions WHERE id = ?1",
                params![retired_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(active, 0);
    }

    #[test]
    fn reseeding_retires_omitted_without_context_questions_and_keeps_rows() {
        let mut falar = sample_pt_verb("falar");
        let pagar = sample_pt_verb("pagar");
        let total_slots = falar.conjugations.len() + pagar.conjugations.len();

        let mut db = Database::open_in_memory().unwrap();
        let initial = db.seed_ground_truth(&[falar.clone(), pagar]).unwrap();
        assert_eq!(initial.without_context_questions, total_slots);

        // Omit `pagar` completely and also remove one conjugation slot from `falar`.
        falar.conjugations.pop().unwrap();
        let remaining_slots = falar.conjugations.len();

        let after = db.seed_ground_truth(&[falar]).unwrap();
        assert_eq!(after.without_context_questions, remaining_slots);

        // All historical question rows stay in place for foreign-key references.
        let total_question_rows: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM questions WHERE mode = 0", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(usize::try_from(total_question_rows).unwrap(), total_slots);

        let retired_rows: i64 = db
            .conn
            .query_row(
                "SELECT COUNT(*) FROM questions WHERE mode = 0 AND active = 0",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            usize::try_from(retired_rows).unwrap(),
            total_slots - remaining_slots
        );
        assert!(db.foreign_key_check_ok().unwrap());
        db.verify_domain_integrity().unwrap();
    }

    #[test]
    fn reseeding_context_questions_preserves_retired_and_retires_omitted() {
        use crate::context::{ContextQuestionSpec, ContextVerifier};

        let verbs = vec![sample_pt_verb("falar"), sample_pt_verb("pagar")];
        let verifier = ContextVerifier::new(&verbs);
        let q1 = verifier
            .verify_one(&ContextQuestionSpec {
                language: Language::PortuguesePt,
                infinitive: Infinitive::new("falar").unwrap(),
                tense: TenseMood::PtPresenteIndicativo,
                person: PersonNumber::FirstSingular,
                cefr_level: CefrLevel::A1,
                sentence_before: "Todos os dias eu ".into(),
                sentence_after: " português.".into(),
                answer_override: None,
            })
            .unwrap();
        let q2 = verifier
            .verify_one(&ContextQuestionSpec {
                language: Language::PortuguesePt,
                infinitive: Infinitive::new("pagar").unwrap(),
                tense: TenseMood::PtPreteritoPerfeitoSimples,
                person: PersonNumber::FirstSingular,
                cefr_level: CefrLevel::A1,
                sentence_before: "Ontem eu ".into(),
                sentence_after: " a conta.".into(),
                answer_override: None,
            })
            .unwrap();

        let mut db = Database::open_in_memory().unwrap();
        db.seed_ground_truth(&verbs).unwrap();
        let initial = db
            .seed_context_questions(&[q1.clone(), q2.clone()])
            .unwrap();
        assert_eq!(initial.with_context_questions, 2);

        // Manually retire q1; re-seeding [q1, q2] must preserve active = 0 on q1.
        let q1_id: i64 = db
            .conn
            .query_row(
                "SELECT id FROM questions WHERE mode = 1 AND sentence_before = ?1",
                params![q1.sentence_before.as_str()],
                |r| r.get(0),
            )
            .unwrap();
        db.conn
            .execute(
                "UPDATE questions SET active = 0 WHERE id = ?1",
                params![q1_id],
            )
            .unwrap();

        let after_reseed = db.seed_context_questions(&[q1.clone(), q2]).unwrap();
        assert_eq!(after_reseed.with_context_questions, 1);

        // Omit q2; re-seeding [q1] retires q2 while retaining both historical rows.
        let after_omit = db.seed_context_questions(&[q1]).unwrap();
        assert_eq!(after_omit.with_context_questions, 0);

        let total_mode1: i64 = db
            .conn
            .query_row("SELECT COUNT(*) FROM questions WHERE mode = 1", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(total_mode1, 2);
        assert!(db.foreign_key_check_ok().unwrap());
    }

    #[test]
    fn load_active_questions_uses_proclisis_override_and_counts_matrix() {
        use crate::context::{ContextQuestionSpec, ContextVerifier};
        use crate::dataset;

        let verbs = dataset::build_ground_truth();
        let verifier = ContextVerifier::new(&verbs);
        let proclisis = verifier
            .verify_one(&ContextQuestionSpec {
                language: Language::PortuguesePt,
                infinitive: Infinitive::new("levantar-se").unwrap(),
                tense: TenseMood::PtPresenteIndicativo,
                person: PersonNumber::FirstPlural,
                cefr_level: CefrLevel::A1,
                sentence_before: "Aos domingos nós nunca ".into(),
                sentence_after: " cedo.".into(),
                answer_override: Some(ConjugatedForm::new("nos levantamos").unwrap()),
            })
            .unwrap();

        let mut db = Database::open_in_memory().unwrap();
        db.seed_ground_truth(&verbs).unwrap();
        db.seed_context_questions(&[proclisis]).unwrap();

        let loaded = db
            .load_active_questions(
                Language::PortuguesePt,
                QuestionMode::WithContext,
                CefrLevel::A1,
            )
            .unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].expected_answer.as_str(), "nos levantamos");
        assert_eq!(
            db.load_active_question_by_id(loaded[0].id)
                .unwrap()
                .unwrap()
                .expected_answer
                .as_str(),
            "nos levantamos"
        );

        let counts = db
            .count_matrix_availability(
                Language::PortuguesePt,
                QuestionMode::WithContext,
                CefrLevel::A1,
            )
            .unwrap();
        assert_eq!(
            counts.get(&(TenseMood::PtPresenteIndicativo, VerbCategory::RegularAr)),
            Some(&1)
        );
    }
}
