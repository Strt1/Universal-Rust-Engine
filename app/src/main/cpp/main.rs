use std::fs::File;
use std::io::Read;
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

#[no_mangle]
pub extern "C" fn java_trigger_path(env: libc::c_void, _class: libc::c_void, path: libc::c_char) -> *mut c_char {
    // Mengonversi pointer C ke String Rust
    let c_str = unsafe { CStr::from_ptr(path) };
    let path_str = c_str.to_string_lossy();

    let result = match File::open(path_str.as_ref()) {
        Ok(mut file) => {
            let mut buffer = Vec::new();
            match file.read_to_end(&mut buffer) {
                Ok(_) => format!("SUCCESS: Path [{}] triggered and read.", path_str),
                Err(e) => format!("READ ERROR: {} on [{}]", e, path_str),
            }
        },
        Err(e) => format!("ACCESS ERROR: {} on [{}]", e, path_str),
    };

    // Mengembalikan string kembali ke Kotlin
    CString::new(result).unwrap().into_raw()
}
