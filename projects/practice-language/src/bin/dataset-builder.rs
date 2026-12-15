use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use practice_language::context::{self, ContextQuestionSpec, ContextVerifier};
use practice_language::dataset;
use practice_language::db::Database;
use practice_language::domain::QuestionMode;
use practice_language::paths;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        },
    }
}

fn resolve_db_path(explicit: Option<&String>) -> Result<PathBuf, String> {
    match explicit {
        Some(path) => Ok(PathBuf::from(path)),
        None => {
            let app_paths = paths::resolve_from_env(None, None)
                .map_err(|e| format!("failed to resolve XDG data directory: {e}"))?;
            Ok(app_paths.database_file)
        },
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
    verbs: &[practice_language::morphology::GeneratedVerb],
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

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("populate-ground-truth") => {
            let db_path = resolve_db_path(args.get(1))?;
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
        Some("import-context") => {
            let Some(input) = args.get(1) else {
                return Err(
                    "usage: dataset-builder import-context <input.json> [sqlite-path]".into(),
                );
            };
            let input_path = PathBuf::from(input);
            let db_path = resolve_db_path(args.get(2))?;
            ensure_parent_dir(&db_path)?;

            let verbs = dataset::build_ground_truth();
            let verified = verify_context_file_verbose(&input_path, &verbs)?;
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
        Some("verify-context") => {
            let Some(input) = args.get(1) else {
                return Err("usage: dataset-builder verify-context <input.json>".into());
            };
            let verbs = dataset::build_ground_truth();
            let verified = verify_context_file_verbose(Path::new(input), &verbs)?;
            println!("verified {} with-context questions", verified.len());
            Ok(())
        },
        Some("export-ground-truth") => {
            let verbs = dataset::build_ground_truth();
            let exported = dataset::export_ground_truth(&verbs);
            let json = serde_json::to_string_pretty(&exported)
                .map_err(|e| format!("failed to serialize ground truth: {e}"))?;
            if let Some(out_path) = args.get(1) {
                fs::write(out_path, json)
                    .map_err(|e| format!("failed to write {out_path}: {e}"))?;
            } else {
                println!("{json}");
            }
            Ok(())
        },
        Some("stats") => {
            let db_path = resolve_db_path(args.get(1))?;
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
        _ => {
            println!(
                "dataset-builder commands:\n  \
                 populate-ground-truth [sqlite-path]\n  \
                 import-context <input.json> [sqlite-path]\n  \
                 verify-context <input.json>\n  \
                 export-ground-truth [out.json]\n  \
                 stats [sqlite-path]"
            );
            Ok(())
        },
    }
}
