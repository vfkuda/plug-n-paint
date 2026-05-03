use std::fmt::{Display, Formatter};
use std::path::PathBuf;

pub type AppResult<T> = Result<T, AppError>;

#[derive(Debug)]
pub enum AppError {
    MissingDirectory(PathBuf),
    InputFileNotFound(PathBuf),
    ParamsFileNotFound(PathBuf),
    InvalidPngPath(PathBuf),
    ImageOpen {
        path: PathBuf,
        source: image::ImageError,
    },
    PluginNotFound(PathBuf),
    PluginLoad {
        path: PathBuf,
        source: libloading::Error,
    },
    PluginSymbolLoad {
        path: PathBuf,
        source: libloading::Error,
    },
    ParamsRead {
        path: PathBuf,
        source: std::io::Error,
    },
    ParamsContainNul,
    InvalidRawImageBuffer,
    ImageSave {
        path: PathBuf,
        source: image::ImageError,
    },
}

impl Display for AppError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::MissingDirectory(path) => {
                write!(f, "directory doesn't exist `{}`", path.display())
            }
            AppError::InputFileNotFound(path) => {
                write!(f, "input file doesn't exist `{}`", path.display())
            }
            AppError::ParamsFileNotFound(path) => {
                write!(f, "params file doesn't exist `{}`", path.display())
            }
            AppError::InvalidPngPath(path) => {
                write!(f, "expected a .png file path, got `{}`", path.display())
            }
            AppError::ImageOpen { path, source } => {
                write!(f, "failed to open image `{}`: {source}", path.display())
            }
            AppError::PluginNotFound(path) => {
                write!(f, "plugin library is not found: `{}`", path.display())
            }
            AppError::PluginLoad { path, source } => {
                write!(
                    f,
                    "failed to load plugin library `{}`: {source}",
                    path.display()
                )
            }
            AppError::PluginSymbolLoad { path, source } => {
                write!(
                    f,
                    "failed to load plugin from `{}`: {source}",
                    path.display()
                )
            }
            AppError::ParamsRead { path, source } => {
                write!(
                    f,
                    "failed to read params file `{}`: {source}",
                    path.display()
                )
            }
            AppError::ParamsContainNul => {
                write!(f, "params file already contains an \\0 byte")
            }
            AppError::InvalidRawImageBuffer => {
                write!(f, "failed to get RgbaImage from raw data")
            }
            AppError::ImageSave { path, source } => {
                write!(f, "failed to save image `{}`: {source}", path.display())
            }
        }
    }
}

impl std::error::Error for AppError {}
