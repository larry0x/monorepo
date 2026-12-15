use std::process::ExitCode;

use clap::Parser;
use practice_language::db::Database;
use practice_language::paths::PathArgs;

#[derive(Debug, Parser)]
#[command(
    name = "practice-language",
    about = "Web server for practicing verb conjugations"
)]
struct Cli {
    #[command(flatten)]
    paths: PathArgs,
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

fn run(cli: &Cli) -> Result<(), String> {
    let app_paths = cli
        .paths
        .resolve()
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

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn parses_config_and_data_dir_flags() {
        let cli = Cli::try_parse_from([
            "practice-language",
            "--config",
            "/etc/pl/config.toml",
            "--data-dir",
            "/var/lib/pl",
        ])
        .unwrap();
        let resolved = cli.paths.resolve().unwrap();
        assert_eq!(resolved.config_file, PathBuf::from("/etc/pl/config.toml"));
        assert_eq!(
            resolved.database_file,
            PathBuf::from("/var/lib/pl/practice-language.sqlite3")
        );
    }
}
