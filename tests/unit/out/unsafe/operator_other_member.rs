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
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct Static {}
impl Static {
    pub unsafe fn operator_call(mut a: i32, mut b: i32) -> i32 {
        return ((a) * (b));
    }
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
#[cpp_into(i32, to_i32)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_call_1(&self) -> i32 {
        return self.v;
    }
    pub unsafe fn operator_call_2(&self, mut a: i32) -> i32 {
        return ((self.v) + (a));
    }
    pub unsafe fn operator_call_3(&self, mut a: i32, mut b: i32) -> i32 {
        return (((self.v) + (a)) + (b));
    }
    pub unsafe fn operator_comma(&self, o: *const S) -> S {
        return S {
            v: (((self.v) * (10)) + ((*o).v)),
        };
    }
    pub unsafe fn to_i32(&self) -> i32 {
        return self.v;
    }
    pub unsafe fn to_bool(&self) -> bool {
        return ((self.v) != (0));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { v: 3 };
    let mut t: S = S { v: 4 };
    assert!(((unsafe { S::operator_call_1(&s,) }) == (3)));
    assert!(((unsafe { S::operator_call_2(&s, 1,) }) == (4)));
    assert!(((unsafe { S::operator_call_3(&s, 1, 2,) }) == (6)));
    assert!((((unsafe { S::operator_comma(&s, &t,) }).v) == (34)));
    let mut i: i32 = (unsafe { S::to_i32(&s) });
    assert!(((i) == (3)));
    assert!((((unsafe { S::to_i32(&s,) }) + (1)) == (4)));
    if (unsafe { S::to_bool(&s) }) {
        assert!((unsafe { S::to_bool(&s,) }));
    } else {
        assert!(false);
    }
    let mut z: S = S { v: 0 };
    assert!((unsafe { S::to_bool(&s,) }));
    assert!(!(unsafe { S::to_bool(&z,) }));
    assert!((unsafe { S::to_bool(&s,) }) && (!(unsafe { S::to_bool(&z,) })));
    let mut st: Static = <Static>::default();
    assert!(((unsafe { Static::operator_call(6, 7,) }) == (42)));
    assert!(((unsafe { S::operator_call_1(&S { v: 5 },) }) == (5)));
    assert!(((unsafe { S::operator_call_3(&S { v: 5 }, 1, 1,) }) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
