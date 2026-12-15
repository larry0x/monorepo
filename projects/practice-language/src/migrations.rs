use rusqlite::Connection;
use sea_query::{
    Alias, ColumnDef, ConditionalStatement, Expr, ExprTrait, ForeignKey, Index, SqliteQueryBuilder,
    Table,
};
use thiserror::Error;

/// Errors raised while running SQLite schema migrations.
#[derive(Debug, Error)]
pub enum MigrationError {
    #[error("SQLite error during migration {version}: {source}")]
    Sqlite {
        version: u32,
        #[source]
        source: rusqlite::Error,
    },
    #[error("database schema version {found} is newer than supported version {supported}")]
    NewerThanSupported { found: u32, supported: u32 },
    #[error("foreign key check failed during migration {version} ({violations} violation(s))")]
    ForeignKeyViolation { version: u32, violations: usize },
}

pub const LATEST_VERSION: u32 = 2;

/// Applies every migration whose number exceeds `PRAGMA user_version`.
pub fn migrate(conn: &mut Connection) -> Result<(), MigrationError> {
    let current: u32 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|source| MigrationError::Sqlite { version: 0, source })?;

    if current > LATEST_VERSION {
        return Err(MigrationError::NewerThanSupported {
            found: current,
            supported: LATEST_VERSION,
        });
    }

    let migrations: &[(u32, fn() -> Vec<String>)] =
        &[(1, migration_0001_sql), (2, migration_0002_sql)];

    for &(version, build_sql) in migrations {
        if version <= current {
            continue;
        }
        apply_one(conn, version, &build_sql())?;
    }

    Ok(())
}

fn apply_one(
    conn: &mut Connection,
    version: u32,
    statements: &[String],
) -> Result<(), MigrationError> {
    // SQLite ignores PRAGMA foreign_keys inside a transaction, so disable it
    // around the migration and verify integrity with PRAGMA foreign_key_check
    // before committing.
    conn.execute_batch("PRAGMA foreign_keys = OFF;")
        .map_err(|source| MigrationError::Sqlite { version, source })?;

    let result = (|| -> Result<(), MigrationError> {
        let tx = conn
            .transaction()
            .map_err(|source| MigrationError::Sqlite { version, source })?;

        for sql in statements {
            tx.execute_batch(sql)
                .map_err(|source| MigrationError::Sqlite { version, source })?;
        }

        let violations: usize = {
            let mut stmt = tx
                .prepare("PRAGMA foreign_key_check")
                .map_err(|source| MigrationError::Sqlite { version, source })?;
            let rows = stmt
                .query_map([], |_row| Ok(()))
                .map_err(|source| MigrationError::Sqlite { version, source })?;
            let mut count = 0usize;
            for row in rows {
                row.map_err(|source| MigrationError::Sqlite { version, source })?;
                count += 1;
            }
            count
        };

        if violations > 0 {
            return Err(MigrationError::ForeignKeyViolation {
                version,
                violations,
            });
        }

        tx.pragma_update(None, "user_version", version)
            .map_err(|source| MigrationError::Sqlite { version, source })?;

        tx.commit()
            .map_err(|source| MigrationError::Sqlite { version, source })?;
        Ok(())
    })();

    let fk_restore = conn
        .execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|source| MigrationError::Sqlite { version, source });

    result?;
    fk_restore?;
    Ok(())
}

/// Migration 0001: creates the ground-truth reference tables (`verbs`,
/// `conjugations`, `questions`) and their indexes.
fn migration_0001_sql() -> Vec<String> {
    let verbs = Table::create()
        .table(Alias::new("verbs"))
        .col(
            ColumnDef::new(Alias::new("id"))
                .integer()
                .not_null()
                .primary_key(),
        )
        .col(
            ColumnDef::new(Alias::new("language_id"))
                .integer()
                .not_null()
                .check(Expr::cust("language_id IN (1, 2)")),
        )
        .col(
            ColumnDef::new(Alias::new("infinitive"))
                .text()
                .not_null()
                .check(Expr::cust("length(infinitive) > 0")),
        )
        .col(
            ColumnDef::new(Alias::new("cefr_level"))
                .integer()
                .not_null()
                .check(Expr::cust("cefr_level IN (1, 2)")),
        )
        .col(
            ColumnDef::new(Alias::new("stem_group"))
                .integer()
                .not_null()
                .check(Expr::cust("stem_group IN (1, 2, 3)")),
        )
        .col(
            ColumnDef::new(Alias::new("is_reflexive"))
                .integer()
                .not_null()
                .check(Expr::cust("is_reflexive IN (0, 1)")),
        )
        .index(
            Index::create()
                .unique()
                .col(Alias::new("language_id"))
                .col(Alias::new("infinitive")),
        )
        .extra("STRICT")
        .to_string(SqliteQueryBuilder);

    let conjugations = Table::create()
        .table(Alias::new("conjugations"))
        .col(
            ColumnDef::new(Alias::new("id"))
                .integer()
                .not_null()
                .primary_key(),
        )
        .col(ColumnDef::new(Alias::new("verb_id")).integer().not_null())
        .col(
            ColumnDef::new(Alias::new("tense_mood_id"))
                .integer()
                .not_null(),
        )
        .col(
            ColumnDef::new(Alias::new("person_number_id"))
                .integer()
                .not_null()
                .check(Expr::cust("person_number_id IN (1, 2, 3, 4, 5)")),
        )
        .col(
            ColumnDef::new(Alias::new("verb_category_id"))
                .integer()
                .not_null()
                .check(Expr::cust("verb_category_id IN (1, 2, 3, 4, 5)")),
        )
        .col(
            ColumnDef::new(Alias::new("form"))
                .text()
                .not_null()
                .check(Expr::cust("length(form) > 0")),
        )
        .foreign_key(
            ForeignKey::create()
                .from(Alias::new("conjugations"), Alias::new("verb_id"))
                .to(Alias::new("verbs"), Alias::new("id")),
        )
        .index(
            Index::create()
                .unique()
                .col(Alias::new("verb_id"))
                .col(Alias::new("tense_mood_id"))
                .col(Alias::new("person_number_id")),
        )
        .extra("STRICT")
        .to_string(SqliteQueryBuilder);

    let questions = Table::create()
        .table(Alias::new("questions"))
        .col(
            ColumnDef::new(Alias::new("id"))
                .integer()
                .not_null()
                .primary_key(),
        )
        .col(
            ColumnDef::new(Alias::new("conjugation_id"))
                .integer()
                .not_null(),
        )
        .col(
            ColumnDef::new(Alias::new("mode"))
                .integer()
                .not_null()
                .check(Expr::cust("mode IN (0, 1)")),
        )
        .col(
            ColumnDef::new(Alias::new("cefr_level"))
                .integer()
                .not_null()
                .check(Expr::cust("cefr_level IN (1, 2)")),
        )
        .col(ColumnDef::new(Alias::new("sentence_before")).text())
        .col(ColumnDef::new(Alias::new("sentence_after")).text())
        .col(ColumnDef::new(Alias::new("answer_override")).text())
        .col(
            ColumnDef::new(Alias::new("active"))
                .integer()
                .not_null()
                .default(1)
                .check(Expr::cust("active IN (0, 1)")),
        )
        .check(Expr::cust(
            "(mode = 0 AND sentence_before IS NULL AND sentence_after IS NULL AND answer_override IS NULL) \
             OR (mode = 1 AND sentence_before IS NOT NULL AND sentence_after IS NOT NULL)",
        ))
        .foreign_key(
            ForeignKey::create()
                .from(Alias::new("questions"), Alias::new("conjugation_id"))
                .to(Alias::new("conjugations"), Alias::new("id")),
        )
        .extra("STRICT")
        .to_string(SqliteQueryBuilder);

    let idx_verbs_lang_cefr = Index::create()
        .name("idx_verbs_lang_cefr")
        .table(Alias::new("verbs"))
        .col(Alias::new("language_id"))
        .col(Alias::new("cefr_level"))
        .to_string(SqliteQueryBuilder);

    let idx_conjugations_tense_cat = Index::create()
        .name("idx_conjugations_tense_cat")
        .table(Alias::new("conjugations"))
        .col(Alias::new("tense_mood_id"))
        .col(Alias::new("verb_category_id"))
        .to_string(SqliteQueryBuilder);

    let idx_questions_lookup = Index::create()
        .name("idx_questions_lookup")
        .table(Alias::new("questions"))
        .col(Alias::new("mode"))
        .col(Alias::new("active"))
        .col(Alias::new("cefr_level"))
        .col(Alias::new("conjugation_id"))
        .to_string(SqliteQueryBuilder);

    let idx_questions_without_context_unique = Index::create()
        .name("idx_questions_without_context_unique")
        .table(Alias::new("questions"))
        .unique()
        .col(Alias::new("conjugation_id"))
        .and_where(Expr::col(Alias::new("mode")).eq(0))
        .to_string(SqliteQueryBuilder);

    vec![
        verbs,
        conjugations,
        questions,
        idx_verbs_lang_cefr,
        idx_conjugations_tense_cat,
        idx_questions_lookup,
        idx_questions_without_context_unique,
    ]
}

/// Migration 0002: adds a partial unique index for idempotent seeding of
/// with-context questions (`mode = 1`).
fn migration_0002_sql() -> Vec<String> {
    let idx_questions_with_context_unique = Index::create()
        .name("idx_questions_with_context_unique")
        .table(Alias::new("questions"))
        .unique()
        .col(Alias::new("conjugation_id"))
        .col(Alias::new("sentence_before"))
        .col(Alias::new("sentence_after"))
        .and_where(Expr::col(Alias::new("mode")).eq(1))
        .to_string(SqliteQueryBuilder);

    vec![idx_questions_with_context_unique]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_are_idempotent_and_enforce_strict_and_fk_constraints() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        migrate(&mut conn).unwrap();

        let version: u32 = conn
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(version, LATEST_VERSION);

        // Foreign keys must remain enabled after migration.
        let fk: i64 = conn
            .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
            .unwrap();
        assert_eq!(fk, 1);

        // Inserting a conjugation for a nonexistent verb must fail.
        let bad_fk = conn.execute(
            "INSERT INTO conjugations (verb_id, tense_mood_id, person_number_id, verb_category_id, form) \
             VALUES (999, 1, 1, 1, 'falo')",
            [],
        );
        assert!(bad_fk.is_err());

        // STRICT table must reject string in INTEGER column.
        let bad_type = conn.execute(
            "INSERT INTO verbs (language_id, infinitive, cefr_level, stem_group, is_reflexive) \
             VALUES ('pt', 'falar', 1, 1, 0)",
            [],
        );
        assert!(bad_type.is_err());
    }
}
