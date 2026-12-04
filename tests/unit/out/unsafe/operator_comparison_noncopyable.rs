extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn operator_eq_0(x: *const S, y: *const S) -> bool {
    return (((*x).data_) == ((*y).data_));
}
pub unsafe fn operator_lt_1(x: *const S, y: *const S) -> bool {
    return (((*x).data_) < ((*y).data_));
}
#[repr(C)]
#[derive(
    FnPtrArg, ZeroInitializationUnsafe, DefaultInitializableUnsafe, MemberwiseUnsafe, Default,
)]
#[memberwise(move_constructor)]
#[derive(ConversionsUnsafe)]
#[conversions(move)]
#[constructor(constructor_1, i32)]
pub struct S {
    data_: i32,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut data: i32) {
        (&raw mut (*this).data_).write(data);
    }
}
impl Cpp17EqualityComparableUnsafe for S {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _x: *const S = __lhs;
                operator_eq_0(_x, __rhs)
            }),
        );
    }
    unsafe fn is_equal(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _x: *const S = __lhs;
            operator_eq_0(_x, __rhs)
        });
    }
}
impl LessThanComparableUnsafe for S {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _x: *const S = __lhs;
                operator_lt_1(_x, __rhs)
            }),
        );
    }
    unsafe fn is_less(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _x: *const S = __lhs;
            operator_lt_1(_x, __rhs)
        });
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(a, S::constructor_1(1));
    object_unsafe!(b, S::constructor_1(2));
    object_unsafe!(c, S::constructor_1(1));
    assert!(
        (unsafe {
            let _x: *const S = &a;
            operator_eq_0(_x, &c)
        })
    );
    assert!(
        (unsafe {
            let _x: *const S = &a;
            operator_lt_1(_x, &b)
        })
    );
    assert!(
        !(unsafe {
            let _x: *const S = &b;
            operator_lt_1(_x, &a)
        })
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
