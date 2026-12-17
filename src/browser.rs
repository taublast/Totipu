use std::{ffi::CString, path::PathBuf};
unsafe extern "C" {
    fn totipu_mobile() -> i32;
    fn totipu_language() -> usize;
    fn totipu_read(key: *const i8, buf: *mut u8, size: usize) -> usize;
    fn totipu_write(key: *const i8, value: *const i8);
    pub fn totipu_audio(data: *const u8, len: usize);
}
pub fn is_mobile() -> bool {
    unsafe { totipu_mobile() != 0 }
}
pub fn system() -> usize {
    unsafe { totipu_language() }
}
pub fn read_to_string(path: PathBuf) -> Result<String, ()> {
    let key = CString::new(path.to_str().ok_or(())?).map_err(|_| ())?;
    let mut buf = [0u8; 256];
    let n = unsafe { totipu_read(key.as_ptr(), buf.as_mut_ptr(), buf.len()) };
    if n == 0 {
        return Err(());
    }
    String::from_utf8(buf[..n].to_vec()).map_err(|_| ())
}
pub fn write(path: PathBuf, value: String) -> Result<(), ()> {
    let key = CString::new(path.to_str().ok_or(())?).map_err(|_| ())?;
    let value = CString::new(value).map_err(|_| ())?;
    unsafe { totipu_write(key.as_ptr(), value.as_ptr()) }
    Ok(())
}
