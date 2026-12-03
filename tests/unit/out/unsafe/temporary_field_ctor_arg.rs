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
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
pub struct Outer {
    pub values: Vec<i32>,
}
impl DefaultConstructibleUnsafe for Outer {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).values).write(Vec::new());
    }
}
pub unsafe fn make_0(__return: *mut Outer) {
    __return.write(Outer {
        values: Vec::from([1, 2, 3, 4]),
    });
    return;
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[cpp_from(Vec<i32 > , construct, ptr)]
pub struct H {
    pub last: i32,
}
impl H {
    pub unsafe fn construct(this: *mut Self, values: *const Vec<i32>) {
        (&raw mut (*this).last).write((&(*values))[(3_usize)]);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(h, H, |h| {
        let mut __tmp_0: Outer = <Outer>::zero_init();
        H::construct(
            h,
            &(*{
                (unsafe { make_0(&raw mut __tmp_0) });
                &mut __tmp_0
            })
            .values,
        )
    });
    (unsafe { libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (h.last)) });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
