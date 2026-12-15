use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use practice_language::context::{self, ContextQuestionSpec, ContextVerifier};
use practice_language::dataset;
use practice_language::db::Database;
use practice_language::domain::QuestionMode;
use practice_language::morphology::GeneratedVerb;
use practice_language::paths::DataPathArgs;

#[derive(Debug, Parser)]
#[command(
    name = "dataset-builder",
    about = "Offline dataset builder and verifier for practice-language"
)]
struct Cli {
    #[command(flatten)]
    paths: DataPathArgs,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Populate verbs, conjugations, and without-context questions into the SQLite database.
    PopulateGroundTruth {
        /// Explicit SQLite database path (defaults to XDG data directory).
        #[arg(long, value_name = "PATH")]
        db: Option<PathBuf>,
    },
    /// Verify and import an external JSON file of with-context questions into the SQLite database.
    ImportContext {
        /// External JSON file of candidate with-context questions.
        input: PathBuf,
        /// Explicit SQLite database path (defaults to XDG data directory).
        #[arg(long, value_name = "PATH")]
        db: Option<PathBuf>,
    },
    /// Run the four-stage automated verifier on an external JSON file without touching any database.
    VerifyContext {
        /// External JSON file of candidate with-context questions.
        input: PathBuf,
    },
    /// Export the generated ground-truth conjugation dataset as JSON.
    ExportGroundTruth {
        /// Output file path (writes to standard output when omitted).
        #[arg(short, long, value_name = "PATH")]
        out: Option<PathBuf>,
    },
    /// Print verb, conjugation, and question counts from the SQLite database.
    Stats {
        /// Explicit SQLite database path (defaults to XDG data directory).
        #[arg(long, value_name = "PATH")]
        db: Option<PathBuf>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        },
    }
}

fn resolve_db_path(paths: &DataPathArgs, explicit: Option<&Path>) -> Result<PathBuf, String> {
    match explicit {
        Some(path) => Ok(path.to_path_buf()),
        None => paths
            .resolve_database_file()
            .map_err(|e| format!("failed to resolve XDG data directory: {e}")),
    }
}

fn ensure_parent_dir(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)
            .map_err(|e| format!("failed to create directory {}: {e}", parent.display()))?;
    }
    Ok(())
}

fn verify_context_file_verbose(
    input_path: &Path,
    verbs: &[GeneratedVerb],
) -> Result<Vec<context::VerifiedContextQuestion>, String> {
    let raw = fs::read_to_string(input_path)
        .map_err(|e| format!("failed to read {}: {e}", input_path.display()))?;
    let specs: Vec<ContextQuestionSpec> = serde_json::from_str(&raw)
        .map_err(|e| format!("failed to parse {}: {e}", input_path.display()))?;
    let verifier = ContextVerifier::new(verbs);
    let mut failures = 0usize;
    for (idx, spec) in specs.iter().enumerate() {
        if let Err(err) = verifier.verify_one(spec) {
            eprintln!(
                "  [#{idx}] {:?} {} {:?} {:?}: {err}",
                spec.language,
                spec.infinitive.as_str(),
                spec.tense,
                spec.person
            );
            failures += 1;
        }
    }
    if failures > 0 {
        return Err(format!(
            "{failures} context question(s) failed verification"
        ));
    }
    verifier
        .verify_all(&specs)
        .map_err(|e| format!("verification failed: {e}"))
}

fn run(cli: &Cli) -> Result<(), String> {
    match &cli.command {
        Command::PopulateGroundTruth { db } => {
            let db_path = resolve_db_path(&cli.paths, db.as_deref())?;
            ensure_parent_dir(&db_path)?;
            let verbs = dataset::build_ground_truth();
            let mut database = Database::open(&db_path)
                .map_err(|e| format!("failed to open {}: {e}", db_path.display()))?;
            let counts = database
                .seed_ground_truth(&verbs)
                .map_err(|e| format!("failed to populate ground truth: {e}"))?;
            if !database
                .foreign_key_check_ok()
                .map_err(|e| format!("foreign key check error: {e}"))?
            {
                return Err("PRAGMA foreign_key_check reported violations".into());
            }
            database
                .verify_domain_integrity()
                .map_err(|e| format!("domain integrity check failed: {e}"))?;
            println!(
                "populated {}: {} verbs, {} conjugations, {} mode={} questions",
                db_path.display(),
                counts.verbs,
                counts.conjugations,
                counts.without_context_questions,
                QuestionMode::WithoutContext.id(),
            );
            Ok(())
        },
        Command::ImportContext { input, db } => {
            let db_path = resolve_db_path(&cli.paths, db.as_deref())?;
            ensure_parent_dir(&db_path)?;

            let verbs = dataset::build_ground_truth();
            let verified = verify_context_file_verbose(input, &verbs)?;
            let mut database = Database::open(&db_path)
                .map_err(|e| format!("failed to open {}: {e}", db_path.display()))?;
            let counts = database
                .seed_context_questions(&verified)
                .map_err(|e| format!("failed to import context questions: {e}"))?;
            if !database
                .foreign_key_check_ok()
                .map_err(|e| format!("foreign key check error: {e}"))?
            {
                return Err("PRAGMA foreign_key_check reported violations".into());
            }
            database
                .verify_domain_integrity()
                .map_err(|e| format!("domain integrity check failed: {e}"))?;
            println!(
                "imported into {}: {} mode={} questions active (total: {} verbs, {} conjugations, {} mode={} questions)",
                db_path.display(),
                counts.with_context_questions,
                QuestionMode::WithContext.id(),
                counts.verbs,
                counts.conjugations,
                counts.without_context_questions,
                QuestionMode::WithoutContext.id(),
            );
            Ok(())
        },
        Command::VerifyContext { input } => {
            let verbs = dataset::build_ground_truth();
            let verified = verify_context_file_verbose(input, &verbs)?;
            println!("verified {} with-context questions", verified.len());
            Ok(())
        },
        Command::ExportGroundTruth { out } => {
            let verbs = dataset::build_ground_truth();
            let exported = dataset::export_ground_truth(&verbs);
            let json = serde_json::to_string_pretty(&exported)
                .map_err(|e| format!("failed to serialize ground truth: {e}"))?;
            if let Some(out_path) = out {
                fs::write(out_path, json)
                    .map_err(|e| format!("failed to write {}: {e}", out_path.display()))?;
            } else {
                println!("{json}");
            }
            Ok(())
        },
        Command::Stats { db } => {
            let db_path = resolve_db_path(&cli.paths, db.as_deref())?;
            let database = Database::open(&db_path)
                .map_err(|e| format!("failed to open {}: {e}", db_path.display()))?;
            let counts = database
                .reference_counts()
                .map_err(|e| format!("failed to query stats: {e}"))?;
            println!(
                "{}: {} verbs, {} conjugations, {} without-context questions, {} with-context questions",
                db_path.display(),
                counts.verbs,
                counts.conjugations,
                counts.without_context_questions,
                counts.with_context_questions,
            );
            Ok(())
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_subcommands_and_flags() {
        let cli = Cli::try_parse_from([
            "dataset-builder",
            "import-context",
            "questions.json",
            "--db",
            "/tmp/test.sqlite3",
        ])
        .unwrap();
        match cli.command {
            Command::ImportContext { input, db } => {
                assert_eq!(input, PathBuf::from("questions.json"));
                assert_eq!(db, Some(PathBuf::from("/tmp/test.sqlite3")));
            },
            other => panic!("unexpected command: {other:?}"),
        }

        let cli2 = Cli::try_parse_from([
            "dataset-builder",
            "--data-dir",
            "/var/lib/pl",
            "populate-ground-truth",
        ])
        .unwrap();
        assert_eq!(
            resolve_db_path(&cli2.paths, None).unwrap(),
            PathBuf::from("/var/lib/pl/practice-language.sqlite3")
        );

        // Resolving via `--data-dir` or `XDG_DATA_HOME` must succeed even when
        // neither `HOME` nor `XDG_CONFIG_HOME` is set.
        let headless_override = DataPathArgs {
            data_dir: Some(PathBuf::from("/var/lib/pl")),
            xdg_data_home: None,
            home: None,
        };
        assert_eq!(
            resolve_db_path(&headless_override, None).unwrap(),
            PathBuf::from("/var/lib/pl/practice-language.sqlite3")
        );

        let headless_xdg = DataPathArgs {
            data_dir: None,
            xdg_data_home: Some("/srv/data".into()),
            home: None,
        };
        assert_eq!(
            resolve_db_path(&headless_xdg, None).unwrap(),
            PathBuf::from("/srv/data/practice-language/practice-language.sqlite3")
        );
    }
}
