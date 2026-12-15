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

/// CLI flags and XDG environment bindings for locating persistent SQLite storage
/// without requiring configuration directory settings.
#[derive(Debug, Clone, Args)]
pub struct DataPathArgs {
    /// Path to the persistent data directory (defaults to XDG data path).
    #[arg(long, value_name = "DIR")]
    pub data_dir: Option<PathBuf>,

    #[arg(long, env = "XDG_DATA_HOME", hide = true)]
    pub xdg_data_home: Option<String>,

    #[arg(long, env = "HOME", hide = true)]
    pub home: Option<String>,
}

impl DataPathArgs {
    /// Resolves only the persistent data directory from these CLI arguments and
    /// XDG environment values.
    pub fn resolve_data_dir(&self) -> Result<PathBuf, PathError> {
        resolve_data_dir(
            self.data_dir.as_deref(),
            self.xdg_data_home.as_deref(),
            self.home.as_deref(),
        )
    }

    /// Resolves only the SQLite database file path from these CLI arguments and
    /// XDG environment values.
    pub fn resolve_database_file(&self) -> Result<PathBuf, PathError> {
        resolve_database_file(
            self.data_dir.as_deref(),
            self.xdg_data_home.as_deref(),
            self.home.as_deref(),
        )
    }
}

/// Shared CLI flags and XDG environment bindings for locating configuration and
/// persistent SQLite storage.
#[derive(Debug, Clone, Args)]
pub struct PathArgs {
    /// Path to the TOML configuration file (defaults to XDG config path).
    #[arg(long, value_name = "PATH")]
    pub config: Option<PathBuf>,

    #[arg(long, env = "XDG_CONFIG_HOME", hide = true)]
    pub xdg_config_home: Option<String>,

    #[command(flatten)]
    pub data: DataPathArgs,
}

impl PathArgs {
    /// Resolves effective configuration, data directory, and SQLite database
    /// paths from these parsed CLI arguments and XDG environment values.
    pub fn resolve(&self) -> Result<AppPaths, PathError> {
        resolve_paths(
            self.config.as_deref(),
            self.data.data_dir.as_deref(),
            self.xdg_config_home.as_deref(),
            self.data.xdg_data_home.as_deref(),
            self.data.home.as_deref(),
        )
    }

    /// Resolves only the SQLite database file path without requiring
    /// configuration directory settings.
    pub fn resolve_database_file(&self) -> Result<PathBuf, PathError> {
        self.data.resolve_database_file()
    }

    /// Resolves only the configuration file path without requiring data
    /// directory settings.
    pub fn resolve_config_file(&self) -> Result<PathBuf, PathError> {
        resolve_config_file(
            self.config.as_deref(),
            self.xdg_config_home.as_deref(),
            self.data.home.as_deref(),
        )
    }
}

/// Pure-function XDG configuration file path resolver:
/// `${XDG_CONFIG_HOME:-$HOME/.config}/practice-language/config.toml`.
pub fn resolve_config_file(
    config_override: Option<&Path>,
    xdg_config_home: Option<&str>,
    home: Option<&str>,
) -> Result<PathBuf, PathError> {
    match config_override {
        Some(path) => Ok(path.to_path_buf()),
        None => {
            let base = resolve_xdg_base(xdg_config_home, home, ".config", "XDG_CONFIG_HOME")?;
            Ok(base.join(APP_DIR_NAME).join(CONFIG_FILE_NAME))
        },
    }
}

/// Pure-function XDG data directory resolver:
/// `${XDG_DATA_HOME:-$HOME/.local/share}/practice-language`.
///
/// Relative values in `XDG_DATA_HOME` are ignored per the XDG specification,
/// falling back to `HOME`. An explicit `data_dir_override` takes precedence
/// without requiring either `XDG_DATA_HOME` or `HOME`.
pub fn resolve_data_dir(
    data_dir_override: Option<&Path>,
    xdg_data_home: Option<&str>,
    home: Option<&str>,
) -> Result<PathBuf, PathError> {
    match data_dir_override {
        Some(path) => Ok(path.to_path_buf()),
        None => {
            let base = resolve_xdg_base(xdg_data_home, home, ".local/share", "XDG_DATA_HOME")?;
            Ok(base.join(APP_DIR_NAME))
        },
    }
}

/// Pure-function SQLite database file path resolver:
/// `<data_dir>/practice-language.sqlite3`.
pub fn resolve_database_file(
    data_dir_override: Option<&Path>,
    xdg_data_home: Option<&str>,
    home: Option<&str>,
) -> Result<PathBuf, PathError> {
    Ok(resolve_data_dir(data_dir_override, xdg_data_home, home)?.join(DB_FILE_NAME))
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
    let config_file = resolve_config_file(config_override, xdg_config_home, home)?;
    let data_dir = resolve_data_dir(data_dir_override, xdg_data_home, home)?;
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

        let data_err = resolve_database_file(None, None, None).unwrap_err();
        assert_eq!(
            data_err,
            PathError::MissingHome {
                xdg_var: "XDG_DATA_HOME"
            }
        );
    }

    #[test]
    fn resolves_database_file_without_config_or_home_env() {
        let from_override =
            resolve_database_file(Some(Path::new("/var/lib/pl")), None, None).unwrap();
        assert_eq!(
            from_override,
            PathBuf::from("/var/lib/pl/practice-language.sqlite3")
        );

        let from_xdg = resolve_database_file(None, Some("/srv/data"), None).unwrap();
        assert_eq!(
            from_xdg,
            PathBuf::from("/srv/data/practice-language/practice-language.sqlite3")
        );

        let args = PathArgs {
            config: None,
            xdg_config_home: None,
            data: DataPathArgs {
                data_dir: Some(PathBuf::from("/var/lib/pl")),
                xdg_data_home: None,
                home: None,
            },
        };
        assert_eq!(
            args.resolve_database_file().unwrap(),
            PathBuf::from("/var/lib/pl/practice-language.sqlite3")
        );
    }
}
