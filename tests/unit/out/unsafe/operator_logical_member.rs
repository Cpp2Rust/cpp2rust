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
    pub unsafe fn operator_not(self: LvalueRef<Const<Self>>) -> bool {
        let this = (self.as_ptr() as *const S);
        return (((*this).v) == (0));
    }
    pub unsafe fn operator_and(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
        return (((*this).v) != (0)) && (((*o).v) != (0));
    }
    pub unsafe fn operator_or(self: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = (self.as_ptr() as *const S);
        let o = (o.as_ptr() as *const S);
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
    assert!(((&raw const f).bind_lvalue_const().operator_not()));
    assert!((!((&raw const t).bind_lvalue_const().operator_not())));
    assert!(
        ({
            let _o: *const S = &t;
            (&raw const t)
                .bind_lvalue_const()
                .operator_and(LvalueRef::bind(_o))
        })
    );
    assert!(
        (!((&raw const t)
            .bind_lvalue_const()
            .operator_and(LvalueRef::bind(&f),)))
    );
    assert!(
        ((&raw const t)
            .bind_lvalue_const()
            .operator_or(LvalueRef::bind(&f),))
    );
    assert!(
        (!({
            let _o: *const S = &f;
            (&raw const f)
                .bind_lvalue_const()
                .operator_or(LvalueRef::bind(_o))
        }))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
