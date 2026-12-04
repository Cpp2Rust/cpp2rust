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
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_not(this: *const Self) -> bool {
        return (((*this).v) == (0));
    }
    pub unsafe fn operator_and(this: *const Self, o: *const S) -> bool {
        return (((*this).v) != (0)) && (((*o).v) != (0));
    }
    pub unsafe fn operator_or(this: *const Self, o: *const S) -> bool {
        return (((*this).v) != (0)) || (((*o).v) != (0));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut t: S = S { v: 1 };
    let mut f: S = S { v: 0 };
    assert!((unsafe { S::operator_not(&raw const f,) }));
    assert!(!(unsafe { S::operator_not(&raw const t,) }));
    assert!(
        (unsafe {
            let _o: *const S = &t;
            S::operator_and(&raw const t, _o)
        })
    );
    assert!(!(unsafe { S::operator_and(&raw const t, &f,) }));
    assert!((unsafe { S::operator_or(&raw const t, &f,) }));
    assert!(
        !(unsafe {
            let _o: *const S = &f;
            S::operator_or(&raw const f, _o)
        })
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
