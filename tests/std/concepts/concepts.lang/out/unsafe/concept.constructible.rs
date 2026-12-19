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
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
pub struct p1_constructible_from_Meters {
    pub value: i32,
}
impl p1_constructible_from_Meters {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_constructible_from_Ratio {
    pub numerator: i32,
    pub denominator: i32,
}
impl p1_constructible_from_Ratio {
    pub unsafe fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const p1_constructible_from_Ratio);
        return (((*this).numerator) / ((*this).denominator));
    }
}
const _: () = assert!(true, "std::constructible_from<Meters, int>");
const _: () = assert!(true, "std::constructible_from<int, const Ratio &>");
const _: () = assert!(!(false), "!std::constructible_from<Meters, const Ratio &>");
pub unsafe fn test_0() {
    let mut source: (i32, p1_constructible_from_Ratio) = (
        (2),
        (p1_constructible_from_Ratio {
            numerator: 9,
            denominator: 3,
        }),
    );
    object!(
        converted,
        ((p1_constructible_from_Meters, i32)),
        |converted| {
            {
                let (__return, (__arg0,)) = (
                    &raw mut (*(converted)).0,
                    ((&mut (source).0).bind_lvalue(),),
                );
                let __arg0 = (__arg0.as_ptr() as *mut i32);
                p1_constructible_from_Meters::constructor_1(__return, (*__arg0));
            };
            {
                let (__return, (__arg0,)) = (
                    &raw mut (*(converted)).1,
                    ((&mut (source).1).bind_lvalue(),),
                );
                let __arg0 = (__arg0.as_ptr() as *mut p1_constructible_from_Ratio);
                __return.write(p1_constructible_from_Ratio::to_i32(LvalueRef::bind(
                    &raw const (*__arg0),
                )));
            };
        }
    );
    assert!(
        ((((*(((&raw const (*(&mut converted as *const (p1_constructible_from_Meters, i32))).0)
            .bind_lvalue_const())
        .as_ptr() as *mut p1_constructible_from_Meters))
            .value)
            == (2))
            && ((*(((&raw const (*(&mut converted as *const (p1_constructible_from_Meters, i32)))
                .1)
                .bind_lvalue_const())
            .as_ptr() as *mut i32))
                == (3)))
    );
}
#[repr(C)]
#[derive(
    TypeTraits, CppRecord, DefaultInitializable, TriviallyDestructible, Memberwise, MoveAssignable,
)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<p1_copy_constructible_NonConstCopy >)]
pub struct p1_copy_constructible_NonConstCopy {
    pub value: i32,
}
impl p1_copy_constructible_NonConstCopy {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<p1_copy_constructible_NonConstCopy>,
    ) {
        let other = (other.as_ptr() as *mut p1_copy_constructible_NonConstCopy);
        (&raw mut (*this).value).write((((*other).value) + (1)));
    }
}
const _: () = assert!(
    true,
    "std::constructible_from<NonConstCopy, NonConstCopy &>"
);
const _: () = assert!(
    !(false),
    "!std::constructible_from<NonConstCopy, const NonConstCopy &>"
);
const _: () = assert!(!(false), "!std::copy_constructible<NonConstCopy>");
pub unsafe fn test_1() {
    object!(
        original,
        p1_copy_constructible_NonConstCopy::constructor_1(1)
    );
    object!(
        copy,
        p1_copy_constructible_NonConstCopy::constructor_2(LvalueRef::bind(&mut original))
    );
    assert!(((copy.value) == (2)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_0();
    test_1();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
