extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
pub struct Element {
    pub id: i64,
    pub value: i64,
}
impl DestructibleUnsafe for Element {
    unsafe fn destroy(this: *mut Self) {
        (unsafe {
            libc::printf(
                c"%ld:%ld ".as_ptr() as *const libc::c_char,
                ((*this).id),
                ((*this).value),
            )
        });
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: *mut Element = libcc2rs::alloc_array_from_unsafe::<Element, _>([
        Element {
            id: 1_i64,
            value: 10_i64,
        },
        Element {
            id: 2_i64,
            value: 20_i64,
        },
        Element {
            id: 3_i64,
            value: 30_i64,
        },
    ]);
    {
        let __p = a;
        if !__p.is_null() {
            for __i in (0..libcc2rs::array_len_unsafe(__p)).rev() {
                DestructibleUnsafe::destroy(__p.add(__i));
            }
            libcc2rs::dealloc_array_unsafe(__p);
        }
    };
    (unsafe { libc::printf(c"\n".as_ptr() as *const libc::c_char) });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
