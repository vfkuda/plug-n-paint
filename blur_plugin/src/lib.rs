use log::{info, warn};
use serde::Deserialize;
use std::ffi::{CStr, c_char};
use std::sync::Once;

const MAX_RADIUS_PARAM: usize = 10;
const MAX_ITERATIONS_PARAM: usize = 5;
static LOGGER_INIT: Once = Once::new();

/// Parameters accepted by the blur plugin.
///
/// Expected format is JSON, for example:
/// `{"radius": 2..10, "iterations": 2..5}`
///
/// Missing fields defaults to:
/// `{"radius": 5, "iterations": 1}`
#[derive(Debug, Deserialize, PartialEq, Eq)]
struct BlurParams {
    #[serde(default = "default_radius")]
    radius: usize,
    #[serde(default = "default_iterations")]
    iterations: usize,
}
impl Default for BlurParams {
    fn default() -> Self {
        Self {
            radius: default_radius(),
            iterations: default_iterations(),
        }
    }
}
impl BlurParams {
    fn valudate_or_default(self) -> Self {
        let radius = self.radius.min(MAX_RADIUS_PARAM);
        let iterations = self.iterations.min(MAX_ITERATIONS_PARAM);
        BlurParams { radius, iterations }
    }
}
fn default_iterations() -> usize {
    1
}
fn default_radius() -> usize {
    5
}

const PLUGIN_NAME: &str = "Blur";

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
            BlurParams::default()
        }
    };
    info!("parameters to apply: {:?}", parsed_params);

    let rgba = unsafe { std::slice::from_raw_parts_mut(rgba_data, buffer_len) };
    blur_image(rgba, width as usize, height as usize, parsed_params);
}

fn init_logger() {
    LOGGER_INIT.call_once(|| {
        let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
            .try_init();
    });
}

fn parse_params(params: *const c_char) -> Option<BlurParams> {
    if params.is_null() {
        return None;
    }

    let raw = unsafe { CStr::from_ptr(params) };
    let text = raw.to_str().unwrap_or_default().trim();

    if text.is_empty() {
        return None;
    }

    let Ok(blur_params) = serde_json::from_str::<BlurParams>(text) else {
        return None;
    };

    Some(blur_params.valudate_or_default())
}

fn blur_image(rgba_data: &mut [u8], width: usize, height: usize, params: BlurParams) {
    for _ in 0..params.iterations {
        for row in 0..height {
            for col in 0..width {
                smooth_pixel(rgba_data, width, height, row, col, params.radius);
            }
        }
    }
}
fn smooth_pixel(
    rgba_data: &mut [u8],
    width: usize,
    height: usize,
    y: usize,
    x: usize,
    radius: usize,
) {
    let mut sums: [u32; 4] = [0; 4];
    let mut count = 0;
    let end_y = height.min(y + radius);
    let end_x = width.min(x + radius);
    for row in y..end_y {
        for col in x..end_x {
            let offset = image_processor::pixel_offset(width, row, col);
            count += 1;
            for rgba_pos in 0..4 {
                sums[rgba_pos] += rgba_data[offset + rgba_pos] as u32;
            }
        }
    }
    if count == 0 {
        return;
    }
    let offset = image_processor::pixel_offset(width, y, x);
    for rgba_pos in 0..4 {
        rgba_data[offset + rgba_pos] = (sums[rgba_pos] / count) as u8;
    }
}

#[cfg(test)]
mod tests {
    use super::{BlurParams, blur_image, parse_params};
    use std::ffi::CString;

    #[test]
    fn test_parse_params() {
        let params = CString::new(r#"{"radius":2,"iterations":1}"#).expect("valid C string");
        let parsed = parse_params(params.as_ptr()).expect("parse params");
        assert_eq!(
            parsed,
            BlurParams {
                radius: 2,
                iterations: 1
            }
        );

        let params = CString::new(r#"{"radius":12,"iterations":6}"#).expect("valid C string");
        let parsed = parse_params(params.as_ptr()).expect("parse params");
        assert_eq!(
            parsed,
            BlurParams {
                radius: 10,
                iterations: 5
            }
        );

        let params = CString::new(r#"{}"#).expect("valid C string");
        let parsed = parse_params(params.as_ptr()).expect("parse params");
        assert_eq!(
            parsed,
            BlurParams {
                radius: 5,
                iterations: 1
            }
        );
    }

    #[test]
    #[rustfmt::skip]
    fn test_blur2() {
        let mut rgba = vec![
1,0,0,0,	2,0,0,0,	3,0,0,0,	4,0,0,0,
2,0,0,0,	3,0,0,0,	4,0,0,0,	5,0,0,0,
3,0,0,0,	4,0,0,0,	5,0,0,0,	6,0,0,0,
7,0,0,0,	8,0,0,0,	9,0,0,0,	10,0,0,0
        ];
        let rgba_b2 = vec![
2,0,0,0,	3,0,0,0,	4,0,0,0,	4,0,0,0,
3,0,0,0,	4,0,0,0,	5,0,0,0,	5,0,0,0,
5,0,0,0,	6,0,0,0,	7,0,0,0,	8,0,0,0,
7,0,0,0,	8,0,0,0,	9,0,0,0,	10,0,0,0
        ];
        blur_image(&mut rgba, 4, 4, BlurParams { radius: 2,iterations:1 });

        println!("4x4");
        for y in 0..4 {
            let o = y * 4 * 4;
            let mut str = String::new();
            for i in 0..(4 * 4) {
                str.push_str(&format!("{}, ", &rgba[o + i]));
            }
            println!("{}", str);
        }

        assert_eq!(rgba, rgba_b2);
    }
}
