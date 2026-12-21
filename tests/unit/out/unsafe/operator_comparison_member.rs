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
    pub v: i32,
}
impl S {
    pub unsafe fn operator_eq(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return (((*this).v) == ((*o).v));
    }
    pub unsafe fn operator_ne(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return (((*this).v) != ((*o).v));
    }
    pub unsafe fn operator_lt_3(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return (((*this).v) < ((*o).v));
    }
    pub unsafe fn operator_gt(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return (((*this).v) > ((*o).v));
    }
    pub unsafe fn operator_le(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return (((*this).v) <= ((*o).v));
    }
    pub unsafe fn operator_ge(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return (((*this).v) >= ((*o).v));
    }
    pub unsafe fn operator_lt_7(self: LvalueRef<Const<Self>>, mut o: i32) -> bool {
        let this = (self.as_ptr() as *const S);
        return (((*this).v) < (o));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: S = S { v: 1 };
    let mut b: S = S { v: 2 };
    let mut c: S = S { v: 1 };
    assert!(
        ((&raw const a)
            .bind_lvalue_const()
            .operator_eq(LvalueRef::bind(&c),))
    );
    assert!(
        ((&raw const a)
            .bind_lvalue_const()
            .operator_ne(LvalueRef::bind(&b),))
    );
    assert!(
        ((&raw const a)
            .bind_lvalue_const()
            .operator_lt_3(LvalueRef::bind(&b),))
    );
    assert!(
        ((&raw const b)
            .bind_lvalue_const()
            .operator_gt(LvalueRef::bind(&a),))
    );
    assert!(
        ((&raw const a)
            .bind_lvalue_const()
            .operator_le(LvalueRef::bind(&c),))
    );
    assert!(
        ((&raw const a)
            .bind_lvalue_const()
            .operator_ge(LvalueRef::bind(&c),))
    );
    assert!(
        (!((&raw const b)
            .bind_lvalue_const()
            .operator_lt_3(LvalueRef::bind(&a),)))
    );
    assert!(((&raw const a).bind_lvalue_const().operator_lt_7(5,)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
