use std::path::Path;

use rusqlite::{Connection, params};
use thiserror::Error;

use crate::domain::{
    CefrLevel, ConjugatedForm, ConjugationId, DomainError, Infinitive, Language, PersonNumber,
    QuestionId, QuestionMode, StemGroup, TenseMood, VerbCategory, VerbId,
};
use crate::migrations::{self, MigrationError};
use crate::morphology::GeneratedVerb;

/// Errors raised by database operations.
#[derive(Debug, Error)]
pub enum DbError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("migration error: {0}")]
    Migration(#[from] MigrationError),
    #[error("domain error: {0}")]
    Domain(#[from] DomainError),
}

/// Row counts of the reference tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReferenceCounts {
    pub verbs: usize,
    pub conjugations: usize,
    pub without_context_questions: usize,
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
    #[cfg(test)]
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
        })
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

    /// Looks up a seeded conjugation slot by `(language, infinitive, tense, person)`.
    #[cfg(test)]
    pub fn find_conjugation(
        &self,
        language: Language,
        infinitive: &str,
        tense: TenseMood,
        person: PersonNumber,
    ) -> Result<Option<(VerbCategory, ConjugatedForm)>, DbError> {
        use rusqlite::OptionalExtension;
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
}
