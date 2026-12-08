use std::{
    env, fs, io,
    path::{Path, PathBuf},
    process::Command,
};

/// Path to the separately installed NeuralRuby AppImage or EXE.
pub const NEURALRUBY_EXECUTABLE: &str = "NEURALRUBY_EXECUTABLE";

/// The external NeuralRuby application selected for this run.
#[derive(Debug)]
pub struct NeuralRubyApplication {
    executable: PathBuf,
}

impl NeuralRubyApplication {
    /// Resolves the configured executable path, without running it.
    pub fn from_env() -> io::Result<Self> {
        let path = env::var_os(NEURALRUBY_EXECUTABLE)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    "set NEURALRUBY_EXECUTABLE to the NeuralRuby AppImage or EXE",
                )
            })?;
        Self::from_path(path)
    }

    /// Resolves an absolute or working-directory-relative executable path.
    pub fn from_path(path: impl AsRef<Path>) -> io::Result<Self> {
        let path = path.as_ref();
        let executable = fs::canonicalize(path).map_err(|error| {
            io::Error::new(error.kind(), format!("{}: {error}", path.display()))
        })?;
        let metadata = fs::metadata(&executable)?;
        if !metadata.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{} is not a file", path.display()),
            ));
        }

        #[cfg(windows)]
        if !executable
            .extension()
            .and_then(std::ffi::OsStr::to_str)
            .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("{} must be a Windows EXE", path.display()),
            ));
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if metadata.permissions().mode() & 0o111 == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!("{} is not executable", path.display()),
                ));
            }
        }

        Ok(Self { executable })
    }

    pub fn executable(&self) -> &Path {
        &self.executable
    }

    /// Prepares a child process. Callers supply arguments supported by their NeuralRuby release.
    pub fn command(&self) -> Command {
        Command::new(&self.executable)
    }
}
