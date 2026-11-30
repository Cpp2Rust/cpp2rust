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
    CopyConstructibleUnsafe,
    CopyAssignableUnsafe,
    Default,
)]
pub struct Outer {
    pub values: Vec<i32>,
}
impl MoveConstructibleUnsafe for Outer {
    unsafe fn move_constructor(&mut self, _a0: *mut Outer) {
        (&raw mut self.values).write(std::mem::take(&mut (*_a0).values));
    }
}
impl MoveAssignableUnsafe for Outer {
    unsafe fn move_assign(&mut self, _a0: *mut Outer) -> *mut Outer {
        {
            self.values = std::mem::take(&mut (*_a0).values);
        };
        return &mut (*(self as *mut Outer));
    }
}
pub unsafe fn make_0() -> Outer {
    return Outer {
        values: Vec::from([1, 2, 3, 4]),
    };
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
#[cpp_from(Vec<i32 > , construct, ptr)]
pub struct H {
    pub last: i32,
}
impl H {
    pub unsafe fn construct(&mut self, values: *const Vec<i32>) {
        (&raw mut self.last).write((&(*values))[(3_usize)]);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut h: H = {
        let mut __v: H = <H>::zero_init();
        H::construct(&mut __v, { &(unsafe { make_0() }).values });
        __v
    };
    (unsafe { libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (h.last)) });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
