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
    ConstructibleFromUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
#[constructible_from(i32, construct, value, explicit)]
pub struct p1_constructible_from_Meters {
    pub value: i32,
}
impl p1_constructible_from_Meters {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.value).write(v);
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
)]
pub struct p1_constructible_from_Ratio {
    pub numerator: i32,
    pub denominator: i32,
}
impl ConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut i32,
    ) {
        let this = unsafe { &*(this.as_ptr() as *const p1_constructible_from_Ratio) };
        to.write(((this.numerator) / (this.denominator)));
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
        let mut __v: std_pair_p1_constructible_from_Meters__int_ =
            <std_pair_p1_constructible_from_Meters__int_>::zero_init();
        std_pair_p1_constructible_from_Meters__int_::construct_1(&mut __v, &mut source);
        __v
    };
    assert!(((converted.0.value) == (2)) && ((converted.1) == (3)));
}
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    ConstructibleFromUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
#[constructible_from(i32, construct, value)]
pub struct p1_copy_constructible_NonConstCopy {
    pub value: i32,
}
impl p1_copy_constructible_NonConstCopy {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.value).write(v);
    }
    pub unsafe fn copy_from(&mut self, other: *mut p1_copy_constructible_NonConstCopy) {
        (&raw mut self.value).write((((*other).value) + (1)));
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
    object_unsafe!(original, p1_copy_constructible_NonConstCopy(1));
    object_unsafe!(
        copy,
        p1_copy_constructible_NonConstCopy::copy_from(&mut original)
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
