use log::{info, warn};
use serde::Deserialize;
use std::ffi::{CStr, c_char};
use std::sync::Once;

const PLUGIN_NAME: &str = "Mirror";
static LOGGER_INIT: Once = Once::new();

/// Parameters accepted by the mirror plugin.
///
/// Expected format is JSON, for example:
/// `{"horizontal": true, "vertical": false}`
///
/// Missing fields default to `false`.
#[derive(Debug, Default, Deserialize, PartialEq, Eq)]
struct FlipParams {
    #[serde(default)]
    horizontal: bool,
    #[serde(default)]
    vertical: bool,
}

/// Flips the image in place according to `params`.
///
/// # Safety
///
/// - `rgba_data` must point to a writable buffer of `width * height * 4` bytes.
/// - `params` must be either null or a valid NUL-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn process_image(
    width: u32,
    height: u32,
    rgba_data: *mut u8,
    params: *const c_char,
) {
    init_logger();
    info!("{PLUGIN_NAME} plugin function invoked");

    // safety checks
    let Some(buffer_len) = image_processor::rgba_buffer_len(width, height) else {
        return;
    };
    if rgba_data.is_null() || buffer_len == 0 {
        return;
    }

    let parsed_params = match parse_params(params) {
        Some(p) => p,
        None => {
            warn!("plugin parameters are missing or invalid, defaults are used");
            FlipParams::default()
        }
    };
    info!("parameters to apply: {:?}", parsed_params);

    // shortcut exit - the date will be the same
    if !parsed_params.horizontal && !parsed_params.vertical {
        return;
    }

    let rgba = unsafe { std::slice::from_raw_parts_mut(rgba_data, buffer_len) };
    flip_image(rgba, width as usize, height as usize, parsed_params);
}

fn init_logger() {
    LOGGER_INIT.call_once(|| {
        let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
            .try_init();
    });
}

fn parse_params(params: *const c_char) -> Option<FlipParams> {
    if params.is_null() {
        return None;
    }

    let raw = unsafe { CStr::from_ptr(params) };
    let text = raw.to_str().unwrap_or_default().trim();

    if text.is_empty() {
        return None;
    }

    serde_json::from_str(text).ok()
}

fn flip_image(rgba_data: &mut [u8], width: usize, height: usize, params: FlipParams) {
    if params.horizontal {
        flip_horizontally(rgba_data, width, height);
    }

    if params.vertical {
        flip_vertically(rgba_data, width, height);
    }
}

fn flip_horizontally(rgba_data: &mut [u8], width: usize, height: usize) {
    for row in 0..height {
        for left in 0..(width / 2) {
            let right = width - 1 - left;
            swap_pixels(rgba_data, width, row, left, row, right);
        }
    }
}

fn flip_vertically(rgba_data: &mut [u8], width: usize, height: usize) {
    for top in 0..(height / 2) {
        let bottom = height - 1 - top;

        for column in 0..width {
            swap_pixels(rgba_data, width, top, column, bottom, column);
        }
    }
}

fn swap_pixels(rgba: &mut [u8], width: usize, y0: usize, x0: usize, y1: usize, x1: usize) {
    let first_offset = image_processor::pixel_offset(width, y0, x0);
    let second_offset = image_processor::pixel_offset(width, y1, x1);

    for rbga_pos in 0..4 {
        rgba.swap(first_offset + rbga_pos, second_offset + rbga_pos);
    }
}

#[cfg(test)]
mod tests {
    use super::{FlipParams, flip_image, parse_params};
    use std::ffi::CString;

    #[test]
    fn test_parse_params() {
        let params =
            CString::new(r#"{"horizontal":true,"vertical":false}"#).expect("valid C string");

        let parsed = parse_params(params.as_ptr()).expect("parse params");

        assert_eq!(
            parsed,
            FlipParams {
                horizontal: true,
                vertical: false,
            }
        );
    }

    #[test]
    fn test_flip_horizontally() {
        let mut rgba = vec![1, 0, 0, 255, 2, 0, 0, 255, 3, 0, 0, 255, 4, 0, 0, 255];

        flip_image(
            &mut rgba,
            4,
            1,
            FlipParams {
                horizontal: true,
                vertical: false,
            },
        );

        assert_eq!(
            rgba,
            vec![4, 0, 0, 255, 3, 0, 0, 255, 2, 0, 0, 255, 1, 0, 0, 255]
        );
    }

    #[test]
    fn test_flip_vertically() {
        let mut rgba = vec![1, 0, 0, 255, 2, 0, 0, 255, 3, 0, 0, 255, 4, 0, 0, 255];

        flip_image(
            &mut rgba,
            2,
            2,
            FlipParams {
                horizontal: false,
                vertical: true,
            },
        );

        assert_eq!(
            rgba,
            vec![3, 0, 0, 255, 4, 0, 0, 255, 1, 0, 0, 255, 2, 0, 0, 255]
        );
    }

    #[test]
    fn test_flip_all() {
        let mut rgba = vec![1, 0, 0, 255, 2, 0, 0, 255, 3, 0, 0, 255, 4, 0, 0, 255];

        flip_image(
            &mut rgba,
            2,
            2,
            FlipParams {
                horizontal: true,
                vertical: true,
            },
        );

        assert_eq!(
            rgba,
            vec![4, 0, 0, 255, 3, 0, 0, 255, 2, 0, 0, 255, 1, 0, 0, 255]
        );
    }
}
