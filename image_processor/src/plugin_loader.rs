use libloading::{Library, Symbol};
use std::ffi::c_char;
use std::path::Path;

pub type ProcessImageFn =
    unsafe extern "C" fn(width: u32, height: u32, rgba_data: *mut u8, params: *const c_char);

pub struct Plugin {
    library: Library,
}

impl Plugin {
    pub fn new(path: impl AsRef<Path>) -> Result<Self, libloading::Error> {
        Ok(Self {
            library: unsafe { Library::new(path.as_ref()) }?,
        })
    }

    pub fn interface(&self) -> Result<PluginInterface<'_>, libloading::Error> {
        Ok(PluginInterface {
            process_image: unsafe { self.library.get(b"process_image") }?,
        })
    }
}

pub struct PluginInterface<'a> {
    pub process_image: Symbol<'a, ProcessImageFn>,
}
