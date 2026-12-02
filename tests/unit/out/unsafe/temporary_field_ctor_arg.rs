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
    CopyAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(move_constructor, move_assign)]
pub struct Outer {
    pub values: Vec<i32>,
}
pub unsafe fn make_0(this: *mut Outer) {
    this.write(Outer {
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
    TriviallyCopyableUnsafe,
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
    let mut h: H = <H>::zero_init();
    {
        let mut __tmp_0: Outer = <Outer>::zero_init();
        H::construct(&mut h, {
            &(*{
                (unsafe { make_0(&mut __tmp_0) });
                &mut __tmp_0
            })
            .values
        })
    };
    (unsafe { libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (h.last)) });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
