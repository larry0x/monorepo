use std::path::{Path, PathBuf};

use clap::Args;
use thiserror::Error;

const APP_DIR_NAME: &str = "practice-language";
const CONFIG_FILE_NAME: &str = "config.toml";
const DB_FILE_NAME: &str = "practice-language.sqlite3";

/// Errors raised while resolving XDG configuration and data paths.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PathError {
    #[error("unable to determine default directory: neither {xdg_var} nor HOME is set")]
    MissingHome { xdg_var: &'static str },
}

/// Resolved runtime paths for configuration and persistent SQLite storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    pub config_file: PathBuf,
    pub data_dir: PathBuf,
    pub database_file: PathBuf,
}

/// Shared CLI flags and XDG environment bindings for locating configuration and
/// persistent SQLite storage.
#[derive(Debug, Clone, Args)]
pub struct PathArgs {
    /// Path to the TOML configuration file (defaults to XDG config path).
    #[arg(long, value_name = "PATH")]
    pub config: Option<PathBuf>,

    /// Path to the persistent data directory (defaults to XDG data path).
    #[arg(long, value_name = "DIR")]
    pub data_dir: Option<PathBuf>,

    #[arg(long, env = "XDG_CONFIG_HOME", hide = true)]
    pub xdg_config_home: Option<String>,

    #[arg(long, env = "XDG_DATA_HOME", hide = true)]
    pub xdg_data_home: Option<String>,

    #[arg(long, env = "HOME", hide = true)]
    pub home: Option<String>,
}

impl PathArgs {
    /// Resolves effective configuration, data directory, and SQLite database
    /// paths from these parsed CLI arguments and XDG environment values.
    pub fn resolve(&self) -> Result<AppPaths, PathError> {
        resolve_paths(
            self.config.as_deref(),
            self.data_dir.as_deref(),
            self.xdg_config_home.as_deref(),
            self.xdg_data_home.as_deref(),
            self.home.as_deref(),
        )
    }
}

/// Pure-function XDG path resolver following the XDG Base Directory specification:
/// - config file: `${XDG_CONFIG_HOME:-$HOME/.config}/practice-language/config.toml`
/// - data dir:    `${XDG_DATA_HOME:-$HOME/.local/share}/practice-language`
/// - database:    `<data_dir>/practice-language.sqlite3`
///
/// Relative values in `XDG_CONFIG_HOME` / `XDG_DATA_HOME` are ignored per the
/// XDG specification, falling back to `HOME`. Explicit `config_override` or
/// `data_dir_override` take precedence when provided.
pub fn resolve_paths(
    config_override: Option<&Path>,
    data_dir_override: Option<&Path>,
    xdg_config_home: Option<&str>,
    xdg_data_home: Option<&str>,
    home: Option<&str>,
) -> Result<AppPaths, PathError> {
    let config_file = match config_override {
        Some(path) => path.to_path_buf(),
        None => {
            let base = resolve_xdg_base(xdg_config_home, home, ".config", "XDG_CONFIG_HOME")?;
            base.join(APP_DIR_NAME).join(CONFIG_FILE_NAME)
        },
    };

    let data_dir = match data_dir_override {
        Some(path) => path.to_path_buf(),
        None => {
            let base = resolve_xdg_base(xdg_data_home, home, ".local/share", "XDG_DATA_HOME")?;
            base.join(APP_DIR_NAME)
        },
    };

    let database_file = data_dir.join(DB_FILE_NAME);
    Ok(AppPaths {
        config_file,
        data_dir,
        database_file,
    })
}

fn resolve_xdg_base(
    xdg_value: Option<&str>,
    home: Option<&str>,
    home_suffix: &str,
    xdg_var: &'static str,
) -> Result<PathBuf, PathError> {
    if let Some(raw) = xdg_value
        && !raw.is_empty()
    {
        let p = Path::new(raw);
        if p.is_absolute() {
            return Ok(p.to_path_buf());
        }
    }
    let home = home
        .filter(|h| !h.is_empty())
        .ok_or(PathError::MissingHome { xdg_var })?;
    Ok(Path::new(home).join(home_suffix))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_default_xdg_paths_from_home() {
        let paths = resolve_paths(None, None, None, None, Some("/home/alice")).unwrap();
        assert_eq!(
            paths.config_file,
            PathBuf::from("/home/alice/.config/practice-language/config.toml")
        );
        assert_eq!(
            paths.data_dir,
            PathBuf::from("/home/alice/.local/share/practice-language")
        );
        assert_eq!(
            paths.database_file,
            PathBuf::from("/home/alice/.local/share/practice-language/practice-language.sqlite3")
        );
    }

    #[test]
    fn honors_absolute_xdg_env_vars_and_ignores_relative_ones() {
        let paths = resolve_paths(
            None,
            None,
            Some("/etc/custom-config"),
            Some("relative/data"),
            Some("/home/alice"),
        )
        .unwrap();
        assert_eq!(
            paths.config_file,
            PathBuf::from("/etc/custom-config/practice-language/config.toml")
        );
        assert_eq!(
            paths.data_dir,
            PathBuf::from("/home/alice/.local/share/practice-language")
        );
    }

    #[test]
    fn cli_overrides_work_without_home_env() {
        let paths = resolve_paths(
            Some(Path::new("/srv/app/config.toml")),
            Some(Path::new("/var/lib/practice-language")),
            None,
            None,
            None,
        )
        .unwrap();
        assert_eq!(paths.config_file, PathBuf::from("/srv/app/config.toml"));
        assert_eq!(
            paths.database_file,
            PathBuf::from("/var/lib/practice-language/practice-language.sqlite3")
        );
    }

    #[test]
    fn errors_when_neither_xdg_nor_home_is_set() {
        let err = resolve_paths(None, None, None, None, None).unwrap_err();
        assert_eq!(
            err,
            PathError::MissingHome {
                xdg_var: "XDG_CONFIG_HOME"
            }
        );
    }
}
