//! `extern "C"` declarations of the C functions of the `fec` module (for differential tests).
use std::os::raw::c_int;
unsafe extern "C" {
    pub fn FecEncode(flit: *mut u8, len: c_int);
    pub fn FecDecode(flit: *mut u8, len: c_int, corrected: *mut c_int) -> c_int;
}
