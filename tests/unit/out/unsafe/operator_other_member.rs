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
pub struct Static {}
impl Static {
    pub unsafe fn operator_call(mut a: i32, mut b: i32) -> i32 {
        return ((a) * (b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_call_1(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (*this).v;
    }
    pub unsafe fn operator_call_2(self: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (((*this).v) + (a));
    }
    pub unsafe fn operator_call_3(self: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return ((((*this).v) + (a)) + (b));
    }
    pub unsafe fn operator_comma(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return S {
            v: ((((*this).v) * (10)) + ((*o).v)),
        };
    }
    pub unsafe fn to_i32(self: LvalueRef<Const<Self>>) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (*this).v;
    }
    pub unsafe fn to_bool(self: LvalueRef<Const<Self>>) -> bool {
        let this = (self.as_ptr() as *const S);
        return (((*this).v) != (0));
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
    assert!((((&raw const s).bind_lvalue_const().operator_call_1()) == (3)));
    assert!((((&raw const s).bind_lvalue_const().operator_call_2(1,)) == (4)));
    assert!((((&raw const s).bind_lvalue_const().operator_call_3(1, 2,)) == (6)));
    assert!(
        ((((&raw const s)
            .bind_lvalue_const()
            .operator_comma(LvalueRef::bind(&t),))
        .v) == (34))
    );
    let mut i: i32 = (&raw const s).bind_lvalue_const().to_i32();
    assert!(((i) == (3)));
    assert!(((((&raw const s).bind_lvalue_const().to_i32()) + (1)) == (4)));
    if (&raw const s).bind_lvalue_const().to_bool() {
        assert!(((&raw const s).bind_lvalue_const().to_bool()));
    } else {
        assert!((false));
    }
    let mut z: S = S { v: 0 };
    assert!(((&raw const s).bind_lvalue_const().to_bool()));
    assert!((!((&raw const z).bind_lvalue_const().to_bool())));
    assert!(
        (((&raw const s).bind_lvalue_const().to_bool())
            && (!((&raw const z).bind_lvalue_const().to_bool())))
    );
    let mut st: Static = <Static>::default();
    assert!(((Static::operator_call(6, 7,)) == (42)));
    {
        temporary!(__tmp_0: S = ZeroInitialization::zero_init());
        assert!(
            (((&(*(temporary!(__tmp_0 = S { v: 5 }))))
                .bind_lvalue_const()
                .operator_call_1())
                == (5))
        )
    };
    {
        temporary!(__tmp_1: S = ZeroInitialization::zero_init());
        assert!(
            (((&(*(temporary!(__tmp_1 = S { v: 5 }))))
                .bind_lvalue_const()
                .operator_call_3(1, 1,))
                == (7))
        )
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
