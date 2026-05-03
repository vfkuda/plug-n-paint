pub mod error;
pub mod plugin_loader;

pub use error::{AppError, AppResult};
pub use plugin_loader::{Plugin, PluginInterface, ProcessImageFn};

#[inline]
pub fn rgba_buffer_len(width: u32, height: u32) -> Option<usize> {
    let pixel_count = (width as usize).checked_mul(height as usize)?;
    pixel_count.checked_mul(4)
}
#[inline]
pub fn pixel_offset(width: usize, row: usize, column: usize) -> usize {
    ((row * width) + column) * 4
}
