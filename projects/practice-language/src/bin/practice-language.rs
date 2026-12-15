use std::process::ExitCode;

use practice_language::db::Database;
use practice_language::paths;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        },
    }
}

fn run() -> Result<(), String> {
    let app_paths = paths::resolve_from_env(None, None)
        .map_err(|e| format!("failed to resolve XDG paths: {e}"))?;

    if !app_paths.database_file.exists() {
        return Err(format!(
            "database not found at {} (build it offline with `dataset-builder`)",
            app_paths.database_file.display()
        ));
    }

    let database = Database::open(&app_paths.database_file)
        .map_err(|e| format!("failed to open {}: {e}", app_paths.database_file.display()))?;
    let counts = database
        .reference_counts()
        .map_err(|e| format!("failed to read database counts: {e}"))?;

    println!(
        "practice-language ready (config: {}, db: {}, verbs: {}, conjugations: {}, without-context: {}, with-context: {})",
        app_paths.config_file.display(),
        app_paths.database_file.display(),
        counts.verbs,
        counts.conjugations,
        counts.without_context_questions,
        counts.with_context_questions,
    );
    Ok(())
}
