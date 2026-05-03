use clap::Parser;
use image::RgbaImage;
use image_processor::{AppError, AppResult, Plugin};
use log::{error, info};
use std::ffi::CString;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Parser)]
#[command(
    author,
    version,
    about = "Plug and Paint",
    long_about = "Processes PNG images with dynamically loaded plugins"
)]
struct Cli {
    /// Path to the input PNG image.
    #[arg(long = "input")]
    input: PathBuf,
    /// Path where the processed image will be written.
    #[arg(long = "output")]
    output: PathBuf,
    /// Plugin name without platform-specific extension, for example `invert`.
    #[arg(long = "plugin")]
    plugin_name: String,
    /// Path to a text file with processing parameters.
    #[arg(long = "params")]
    params: PathBuf,
    /// Directory containing the plugin library.
    #[arg(long = "plugin-path", default_value = "target/debug")]
    plugin_path: PathBuf,
}

impl Cli {
    fn plugin_file_name(&self) -> String {
        format!(
            "{}{}_plugin.{}",
            std::env::consts::DLL_PREFIX,
            self.plugin_name,
            std::env::consts::DLL_EXTENSION
        )
    }
    fn plugin_full_path(&self) -> PathBuf {
        self.plugin_path.join(self.plugin_file_name())
    }
}

fn validate_png_path(path: &Path) -> AppResult<()> {
    // if parent dir specified does it exist?
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty())
        && !parent.is_dir()
    {
        return Err(AppError::MissingDirectory(parent.to_path_buf()));
    }

    // is .png file
    let is_png = path
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| ext.eq_ignore_ascii_case("png"));

    if !is_png {
        return Err(AppError::InvalidPngPath(path.to_path_buf()));
    };
    Ok(())
}

fn validate_existing_input_file(path: &Path) -> AppResult<()> {
    if !path.is_file() {
        return Err(AppError::InputFileNotFound(path.to_path_buf()));
    }

    Ok(())
}

fn validate_existing_params_file(path: &Path) -> AppResult<()> {
    if !path.is_file() {
        return Err(AppError::ParamsFileNotFound(path.to_path_buf()));
    }

    Ok(())
}

fn run(cli: Cli) -> AppResult<()> {
    // validate paths and files
    validate_png_path(&cli.input)?;
    validate_png_path(&cli.output)?;
    validate_existing_input_file(&cli.input)?;
    validate_existing_params_file(&cli.params)?;

    // go..
    info!("loading image from {}", cli.input.display());
    let mut loaded_image = load_rgba_image(&cli.input)?;

    let plugin_path = cli.plugin_full_path();
    info!("loading plugin from {}", plugin_path.display());
    let plugin = load_plugin(&plugin_path)?;
    let plugin_interface = plugin
        .interface()
        .map_err(|source| AppError::PluginSymbolLoad {
            path: plugin_path.clone(),
            source,
        })?;

    info!("loading processing params from {}", cli.params.display());
    let params = load_params(&cli.params)?;

    info!("processing image in memory");
    apply_plugin(&plugin_interface, &mut loaded_image, &params);

    info!("saving results to {}", cli.output.display());
    save_rgba_image(&cli.output, loaded_image)?;

    Ok(())
}

struct LoadedImage {
    width: u32,
    height: u32,
    rgba_pixels: Vec<u8>,
}

fn load_rgba_image(path: &Path) -> AppResult<LoadedImage> {
    let image = image::open(path).map_err(|source| AppError::ImageOpen {
        path: path.to_path_buf(),
        source,
    })?;

    let rgba_image = image.to_rgba8();

    let (width, height) = rgba_image.dimensions();
    let rgba_pixels = rgba_image.into_raw();

    Ok(LoadedImage {
        width,
        height,
        rgba_pixels,
    })
}

fn load_plugin(path: &Path) -> AppResult<Plugin> {
    if !path.is_file() {
        return Err(AppError::PluginNotFound(path.to_path_buf()));
    }

    Plugin::new(path).map_err(|source| AppError::PluginLoad {
        path: path.to_path_buf(),
        source,
    })
}

fn get_params_cstr(raw: String) -> AppResult<CString> {
    CString::new(raw).map_err(|_| AppError::ParamsContainNul)
}
fn load_params(path: &Path) -> AppResult<CString> {
    let raw = fs::read_to_string(path).map_err(|source| AppError::ParamsRead {
        path: path.to_path_buf(),
        source,
    })?;
    get_params_cstr(raw)
}

fn apply_plugin(
    plugin_interface: &image_processor::PluginInterface<'_>,
    image: &mut LoadedImage,
    params: &CString,
) {
    unsafe {
        (plugin_interface.process_image)(
            image.width,
            image.height,
            image.rgba_pixels.as_mut_ptr(),
            params.as_ptr(),
        );
    }
}

fn save_rgba_image(path: &Path, image: LoadedImage) -> AppResult<()> {
    let rgba_image = RgbaImage::from_raw(image.width, image.height, image.rgba_pixels)
        .ok_or(AppError::InvalidRawImageBuffer)?;

    rgba_image.save(path).map_err(|source| AppError::ImageSave {
        path: path.to_path_buf(),
        source,
    })
}

fn main() {
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .try_init();
    let cli = Cli::parse();

    if let Err(error) = run(cli) {
        error!("{error}");
        std::process::exit(1);
    }
}
