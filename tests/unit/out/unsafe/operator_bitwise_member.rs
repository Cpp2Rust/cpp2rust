#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: u32,
}
impl S {
    pub unsafe fn operator_bitnot(self: LvalueRef<Const<Self>>) -> S {
        let this = (self.as_ptr() as *const S);
        return S { v: !(*this).v };
    }
    pub unsafe fn operator_bitand(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) & ((*o).v)),
        };
    }
    pub unsafe fn operator_bitor(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) | ((*o).v)),
        };
    }
    pub unsafe fn operator_bitxor(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: (((*this).v) ^ ((*o).v)),
        };
    }
    pub unsafe fn operator_shl(self: LvalueRef<Const<Self>>, mut n: i32) -> S {
        let this = (self.as_ptr() as *const S);
        return S {
            v: (((*this).v) << (n)),
        };
    }
    pub unsafe fn operator_shr(self: LvalueRef<Const<Self>>, mut n: i32) -> S {
        let this = (self.as_ptr() as *const S);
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
    assert!(((((&raw const a).bind_lvalue_const().operator_bitnot()).v) == (!12_u32)));
    assert!(
        ((((&raw const a)
            .bind_lvalue_const()
            .operator_bitand(LvalueRef::bind(&b),))
        .v) == (8_u32))
    );
    assert!(
        ((((&raw const a)
            .bind_lvalue_const()
            .operator_bitor(LvalueRef::bind(&b),))
        .v) == (14_u32))
    );
    assert!(
        ((((&raw const a)
            .bind_lvalue_const()
            .operator_bitxor(LvalueRef::bind(&b),))
        .v) == (6_u32))
    );
    assert!(((((&raw const a).bind_lvalue_const().operator_shl(2,)).v) == (48_u32)));
    assert!(((((&raw const a).bind_lvalue_const().operator_shr(2,)).v) == (3_u32)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
