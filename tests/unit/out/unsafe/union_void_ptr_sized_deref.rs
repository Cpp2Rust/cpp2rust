extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type Width_enum = u32;
pub const Width_enum_W_64: Width_enum = 0;
pub const Width_enum_W_32: Width_enum = 1;
pub const Width_enum_W_16: Width_enum = 2;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
)]
pub union anon_0 {
    pub text: *const libc::c_char,
    pub handle: *mut ::libc::c_void,
    pub signed_n: i64,
    pub f: f64,
}
impl Default for anon_0 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct Sink {
    pub width: Width_enum,
    pub out: anon_0,
}
pub unsafe fn write_count_1(mut s: *mut Sink, mut count: i64) {
    'switch: {
        match { ((*s).width as u32) } {
            __v if __v == ((Width_enum_W_64 as i32) as u32) => {
                (*((*s).out.handle as *mut i64)) = count;
                break 'switch;
            }
            __v if __v == ((Width_enum_W_32 as i32) as u32) => {
                (*((*s).out.handle as *mut i32)) = (count as i32);
                break 'switch;
            }
            __v if __v == ((Width_enum_W_16 as i32) as u32) => {
                (*((*s).out.handle as *mut i16)) = (count as i16);
                break 'switch;
            }
            _ => {}
        }
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut buf64: i64 = 0_i64;
    let mut buf32: i32 = 0;
    let mut buf16: i16 = 0_i16;
    let mut s: Sink = <Sink>::default();
    s.width = Width_enum_W_64;
    s.out.handle = ((&mut buf64 as *mut i64) as *mut ::libc::c_void);
    (unsafe { write_count_1((&mut s as *mut Sink), 1234605616436508552_i64) });
    assert!(((buf64) == (1234605616436508552_i64)));
    s.width = Width_enum_W_32;
    s.out.handle = ((&mut buf32 as *mut i32) as *mut ::libc::c_void);
    (unsafe { write_count_1((&mut s as *mut Sink), 305419896_i64) });
    assert!(((buf32) == (305419896)));
    s.width = Width_enum_W_16;
    s.out.handle = ((&mut buf16 as *mut i16) as *mut ::libc::c_void);
    (unsafe { write_count_1((&mut s as *mut Sink), 4660_i64) });
    assert!(((buf16 as i32) == (4660)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
