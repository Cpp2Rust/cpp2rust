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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
#[constructor(constructor_1, explicit, value(i32))]
pub struct p1_constructible_from_Meters {
    pub value: i32,
}
impl p1_constructible_from_Meters {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
}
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
#[conversion_function(conversion_function_1, i32, const_lvalue_ref, explicit)]
pub struct p1_constructible_from_Ratio {
    pub numerator: i32,
    pub denominator: i32,
}
impl p1_constructible_from_Ratio {
    pub unsafe fn conversion_function_1(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        __return: *mut i32,
    ) {
        let this = this.as_ptr() as *mut p1_constructible_from_Ratio;
        __return.write((((*this).numerator) / ((*this).denominator)));
        return;
    }
}
const _: () = assert!(true, "std::constructible_from<Meters, int>");
const _: () = assert!(true, "std::constructible_from<int, const Ratio &>");
const _: () = assert!(!(false), "!std::constructible_from<Meters, const Ratio &>");
pub unsafe fn test_0() {
    let mut source: (i32, p1_constructible_from_Ratio) = (
        2,
        (p1_constructible_from_Ratio {
            numerator: 9,
            denominator: 3,
        }),
    );
    let mut converted: (p1_constructible_from_Meters, i32) = {
        object_unsafe!(__first, p1_constructible_from_Meters, |__this| {
            ConstructibleFromUnsafe::construct(
                __this,
                (LvalueRefUnsafe::<i32>::bind(&raw mut source.0),),
            )
        });
        object_unsafe!(__second, i32, |__this| ConstructibleFromUnsafe::construct(
            __this,
            (LvalueRefUnsafe::<p1_constructible_from_Ratio>::bind(
                &raw mut source.1
            ),)
        ));
        (
            move_constructed_unsafe(&raw mut __first),
            move_constructed_unsafe(&raw mut __second),
        )
    };
    assert!(((converted.0.value) == (2)) && ((converted.1) == (3)));
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
#[derive(ConversionsUnsafe)]
#[constructor(constructor_1, value(i32))]
#[constructor(constructor_2, lvalue_ref(p1_copy_constructible_NonConstCopy))]
pub struct p1_copy_constructible_NonConstCopy {
    pub value: i32,
}
impl p1_copy_constructible_NonConstCopy {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).value).write(v);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRefUnsafe<p1_copy_constructible_NonConstCopy>,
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
    object_unsafe!(
        original,
        p1_copy_constructible_NonConstCopy::constructor_1(1)
    );
    object_unsafe!(
        copy,
        p1_copy_constructible_NonConstCopy::constructor_2(LvalueRefUnsafe::bind(&mut original))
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
    (unsafe { test_0() });
    (unsafe { test_1() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
