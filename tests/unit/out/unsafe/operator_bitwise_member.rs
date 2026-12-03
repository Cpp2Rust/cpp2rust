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
    pub v: u32,
}
impl S {
    pub unsafe fn operator_bitnot(this: *const Self) -> S {
        return S { v: !(*this).v };
    }
    pub unsafe fn operator_bitand(this: *const Self, o: *const S) -> S {
        return S {
            v: (((*this).v) & ((*o).v)),
        };
    }
    pub unsafe fn operator_bitor(this: *const Self, o: *const S) -> S {
        return S {
            v: (((*this).v) | ((*o).v)),
        };
    }
    pub unsafe fn operator_bitxor(this: *const Self, o: *const S) -> S {
        return S {
            v: (((*this).v) ^ ((*o).v)),
        };
    }
    pub unsafe fn operator_shl(this: *const Self, mut n: i32) -> S {
        return S {
            v: (((*this).v) << (n)),
        };
    }
    pub unsafe fn operator_shr(this: *const Self, mut n: i32) -> S {
        return S {
            v: (((*this).v) >> (n)),
        };
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: S = S { v: 12_u32 };
    let mut b: S = S { v: 10_u32 };
    assert!((((unsafe { S::operator_bitnot(&raw const a,) }).v) == (!12_u32)));
    assert!((((unsafe { S::operator_bitand(&raw const a, &b,) }).v) == (8_u32)));
    assert!((((unsafe { S::operator_bitor(&raw const a, &b,) }).v) == (14_u32)));
    assert!((((unsafe { S::operator_bitxor(&raw const a, &b,) }).v) == (6_u32)));
    assert!((((unsafe { S::operator_shl(&raw const a, 2,) }).v) == (48_u32)));
    assert!((((unsafe { S::operator_shr(&raw const a, 2,) }).v) == (3_u32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
