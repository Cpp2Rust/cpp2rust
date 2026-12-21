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
    pub unsafe fn operator_eq(self: LvalueRef<Const<Self>>, mut o: i32) -> bool {
        let this = (self.as_ptr() as *const S);
        return (((*this).v) == (o));
    }
    pub unsafe fn operator_ne(self: LvalueRef<Const<Self>>, mut o: i32) -> bool {
        let this = (self.as_ptr() as *const S);
        return (((*this).v) != (o));
    }
    pub unsafe fn operator_lt(self: LvalueRef<Const<Self>>, mut o: i32) -> bool {
        let this = (self.as_ptr() as *const S);
        return (((*this).v) < (o));
    }
    pub unsafe fn operator_gt(self: LvalueRef<Const<Self>>, mut o: f64) -> bool {
        let this = (self.as_ptr() as *const S);
        return (((*this).v as f64) > (o));
    }
    pub unsafe fn operator_le(self: LvalueRef<Const<Self>>, mut o: i64) -> bool {
        let this = (self.as_ptr() as *const S);
        return (((*this).v as i64) <= (o));
    }
    pub unsafe fn operator_ge(self: LvalueRef<Const<Self>>, mut o: *const libc::c_char) -> bool {
        let this = (self.as_ptr() as *const S);
        return (((*this).v) >= (((*o) as i32) - (('0' as libc::c_char) as i32)));
    }
}
pub unsafe fn operator_eq_0(mut a: i32, b: LvalueRef<Const<S>>) -> bool {
    let b = (b.as_ptr() as *const S);
    return ((a) == ((*b).v));
}
pub unsafe fn operator_ne_1(mut a: i32, b: LvalueRef<Const<S>>) -> bool {
    let b = (b.as_ptr() as *const S);
    return ((a) != ((*b).v));
}
pub unsafe fn operator_lt_2(mut a: i32, b: LvalueRef<Const<S>>) -> bool {
    let b = (b.as_ptr() as *const S);
    return ((a) < ((*b).v));
}
pub unsafe fn operator_gt_3(mut a: f64, b: LvalueRef<Const<S>>) -> bool {
    let b = (b.as_ptr() as *const S);
    return ((a) > ((*b).v as f64));
}
pub unsafe fn operator_le_4(mut a: i64, b: LvalueRef<Const<S>>) -> bool {
    let b = (b.as_ptr() as *const S);
    return ((a) <= ((*b).v as i64));
}
pub unsafe fn operator_ge_5(mut a: *const libc::c_char, b: LvalueRef<Const<S>>) -> bool {
    let b = (b.as_ptr() as *const S);
    return ((((*a) as i32) - (('0' as libc::c_char) as i32)) >= ((*b).v));
}
pub unsafe fn operator_lt_6(a: LvalueRef<S>, mut b: i32) -> bool {
    let a = (a.as_ptr() as *mut S);
    return ((((*a).v) + (1)) < (b));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { v: 5 };
    let cs: *const S = &s;
    assert!(((&raw const (*cs)).bind_lvalue_const().operator_eq(5,)));
    assert!(((&raw const (*cs)).bind_lvalue_const().operator_ne(4,)));
    assert!(((&raw const (*cs)).bind_lvalue_const().operator_lt(6,)));
    assert!(((&raw const (*cs)).bind_lvalue_const().operator_gt(4.5_f64,)));
    assert!(((&raw const (*cs)).bind_lvalue_const().operator_le(5_i64,)));
    assert!(
        ((&raw const (*cs))
            .bind_lvalue_const()
            .operator_ge(c"3".as_ptr(),))
    );
    assert!((operator_eq_0(5, LvalueRef::bind(&s),)));
    assert!((operator_ne_1(4, LvalueRef::bind(&s),)));
    assert!((operator_lt_2(4, LvalueRef::bind(&s),)));
    assert!((operator_gt_3(5.5_f64, LvalueRef::bind(&s),)));
    assert!((operator_le_4(5_i64, LvalueRef::bind(&s),)));
    assert!((operator_ge_5(c"7".as_ptr(), LvalueRef::bind(&s),)));
    assert!(
        ({
            let _a: *mut S = &mut s;
            operator_lt_6(LvalueRef::bind(_a), 7)
        })
    );
    assert!(
        (!({
            let _a: *mut S = &mut s;
            operator_lt_6(LvalueRef::bind(_a), 6)
        }))
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
