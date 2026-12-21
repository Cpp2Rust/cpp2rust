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
    pub unsafe fn operator_add_1(self: LvalueRef<Self>, mut a: i32) -> i32 {
        let this = (self.as_ptr() as *mut S);
        return (((*this).v) + (a));
    }
    pub unsafe fn operator_add_2(self: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return ((((*this).v) + (a)) + (1));
    }
    pub unsafe fn operator_add_3(self: LvalueRef<Self>, mut a: i32) -> i32 {
        let this = (self.as_ptr() as *mut S);
        return ((((*this).v) + (a)) + (2));
    }
    pub unsafe fn operator_sub_4(self: LvalueRef<Self>, mut a: i32) -> i32 {
        let this = (self.as_ptr() as *mut S);
        return (((*this).v) - (a));
    }
    pub unsafe fn operator_sub_5(self: RvalueRef<Self>, mut a: i32) -> i32 {
        let this = (self.as_ptr() as *mut S);
        return ((((*this).v) - (a)) - (1));
    }
    pub unsafe fn operator_mul_6(self: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return (((*this).v) * (a));
    }
    pub unsafe fn operator_mul_7(self: RvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return ((((*this).v) * (a)) * (2));
    }
    pub unsafe fn operator_index_8(self: LvalueRef<Self>, mut i: i32) -> i32 {
        let this = (self.as_ptr() as *mut S);
        return (((*this).v) + (i));
    }
    pub unsafe fn operator_index_9(self: LvalueRef<Const<Self>>, mut i: i32) -> i32 {
        let this = (self.as_ptr() as *const S);
        return ((((*this).v) + (i)) + (100));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { v: 10 };
    let cs: S = S { v: 10 };
    let mut vs: S = S { v: 10 };
    assert!((((&raw mut s).bind_lvalue().operator_add_1(1,)) == (11)));
    assert!((((&raw const cs).bind_lvalue_const().operator_add_2(1,)) == (12)));
    assert!((((&raw mut vs).bind_lvalue().operator_add_3(1,)) == (13)));
    assert!((((&raw mut s).bind_lvalue().operator_sub_4(1,)) == (9)));
    {
        temporary!(__tmp_0: S = ZeroInitialization::zero_init());
        assert!(
            (((&mut (*(temporary!(__tmp_0 = S { v: 10 }))))
                .bind_rvalue()
                .operator_sub_5(1,))
                == (8))
        )
    };
    assert!((((&raw const s).bind_lvalue_const().operator_mul_6(3,)) == (30)));
    assert!((((&raw const cs).bind_lvalue_const().operator_mul_6(3,)) == (30)));
    {
        temporary!(__tmp_1: S = ZeroInitialization::zero_init());
        assert!(
            (((&(*(temporary!(__tmp_1 = S { v: 10 }))))
                .bind_rvalue_const()
                .operator_mul_7(3,))
                == (60))
        )
    };
    assert!((((&raw mut s).bind_lvalue().operator_index_8(2,)) == (12)));
    assert!((((&raw const cs).bind_lvalue_const().operator_index_9(2,)) == (112)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
