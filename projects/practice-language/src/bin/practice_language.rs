use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use practice_language::config::{self, AppConfig};
use practice_language::db::Database;
use practice_language::paths::PathArgs;
use practice_language::server::{self, AppState};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(
    name = "practice-language",
    about = "Web server for practicing verb conjugations"
)]
struct Cli {
    #[command(flatten)]
    paths: PathArgs,

    /// Socket address to listen on (overrides `bind` in config.toml).
    #[arg(long, value_name = "ADDR")]
    bind: Option<SocketAddr>,
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("error: {msg}");
            ExitCode::FAILURE
        },
    }
}

struct RuntimeSettings {
    config_file: Option<PathBuf>,
    database_file: PathBuf,
    config: AppConfig,
}

fn load_runtime_config(cli: &Cli) -> Result<RuntimeSettings, String> {
    let database_file = cli
        .paths
        .resolve_database_file()
        .map_err(|e| format!("failed to resolve XDG data directory: {e}"))?;

    let (config_file, file_config) = match cli.paths.resolve_config_file() {
        Ok(path) => {
            let loaded = config::load_config_file(&path, cli.paths.config.is_some())
                .map_err(|e| format!("failed to load configuration: {e}"))?;
            (Some(path), loaded)
        },
        Err(_) if cli.paths.config.is_none() => (None, AppConfig::default()),
        Err(e) => return Err(format!("failed to resolve XDG config directory: {e}")),
    };

    let effective = config::apply_cli_overrides(file_config, cli.bind);
    Ok(RuntimeSettings {
        config_file,
        database_file,
        config: effective,
    })
}

async fn run(cli: &Cli) -> Result<(), String> {
    let settings = load_runtime_config(cli)?;

    let filter = EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new(&settings.config.log_level))
        .map_err(|e| format!("invalid log level `{}`: {e}", settings.config.log_level))?;
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();

    if !settings.database_file.exists() {
        return Err(format!(
            "database not found at {} (build it offline with `dataset-builder`)",
            settings.database_file.display()
        ));
    }

    let database = Database::open(&settings.database_file)
        .map_err(|e| format!("failed to open {}: {e}", settings.database_file.display()))?;
    let counts = database
        .reference_counts()
        .map_err(|e| format!("failed to read database counts: {e}"))?;

    let bind_addr = settings.config.bind;
    let listener = TcpListener::bind(bind_addr)
        .await
        .map_err(|e| format!("failed to bind {bind_addr}: {e}"))?;

    tracing::info!(
        bind = %bind_addr,
        config = settings
            .config_file
            .as_ref()
            .map(|p| p.display().to_string())
            .as_deref()
            .unwrap_or("<default>"),
        database = %settings.database_file.display(),
        verbs = counts.verbs,
        conjugations = counts.conjugations,
        without_context_questions = counts.without_context_questions,
        with_context_questions = counts.with_context_questions,
        "practice-language server listening"
    );

    let app = server::router(AppState::new(database, settings.config));
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|e| format!("server exited with error: {e}"))?;

    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sigterm) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sigterm.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn parses_config_data_dir_and_bind_flags() {
        let cli = Cli::try_parse_from([
            "practice-language",
            "--config",
            "/etc/pl/config.toml",
            "--data-dir",
            "/var/lib/pl",
            "--bind",
            "127.0.0.1:9090",
        ])
        .unwrap();
        let resolved = cli.paths.resolve().unwrap();
        assert_eq!(resolved.config_file, PathBuf::from("/etc/pl/config.toml"));
        assert_eq!(
            resolved.database_file,
            PathBuf::from("/var/lib/pl/practice-language.sqlite3")
        );
        assert_eq!(
            cli.bind,
            Some("127.0.0.1:9090".parse::<SocketAddr>().unwrap())
        );
    }

    #[test]
    fn load_runtime_config_merges_toml_and_bind_override() {
        let tmp = tempfile::tempdir().unwrap();
        let cfg_path = tmp.path().join("config.toml");
        std::fs::write(
            &cfg_path,
            "bind = \"127.0.0.1:3000\"\nlog_level = \"debug\"\n",
        )
        .unwrap();

        let cli = Cli::try_parse_from([
            "practice-language",
            "--config",
            cfg_path.to_str().unwrap(),
            "--data-dir",
            tmp.path().to_str().unwrap(),
            "--bind",
            "127.0.0.1:4000",
        ])
        .unwrap();
        let settings = load_runtime_config(&cli).unwrap();
        assert_eq!(
            settings.config.bind,
            "127.0.0.1:4000".parse::<SocketAddr>().unwrap()
        );
        assert_eq!(settings.config.log_level, "debug");
    }

    #[test]
    fn load_runtime_config_succeeds_without_home_when_data_dir_is_supplied() {
        use practice_language::paths::DataPathArgs;

        let cli = Cli {
            paths: PathArgs {
                config: None,
                xdg_config_home: None,
                data: DataPathArgs {
                    data_dir: Some(PathBuf::from("/var/lib/pl")),
                    xdg_data_home: None,
                    home: None,
                },
            },
            bind: Some("0.0.0.0:8080".parse::<SocketAddr>().unwrap()),
        };
        let settings = load_runtime_config(&cli).unwrap();
        assert_eq!(settings.config_file, None);
        assert_eq!(
            settings.database_file,
            PathBuf::from("/var/lib/pl/practice-language.sqlite3")
        );
        assert_eq!(
            settings.config.bind,
            "0.0.0.0:8080".parse::<SocketAddr>().unwrap()
        );
    }
}
