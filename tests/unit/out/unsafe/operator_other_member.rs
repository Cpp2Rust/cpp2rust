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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct Static {}
impl Static {
    pub unsafe fn operator_call(mut a: i32, mut b: i32) -> i32 {
        return ((a) * (b));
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
#[conversion_function(conversion_function_5, i32, const_lvalue_ref)]
#[conversion_function(conversion_function_6, bool, const_lvalue_ref, explicit)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_call_1(this: *const Self) -> i32 {
        return (*this).v;
    }
    pub unsafe fn operator_call_2(this: *const Self, mut a: i32) -> i32 {
        return (((*this).v) + (a));
    }
    pub unsafe fn operator_call_3(this: *const Self, mut a: i32, mut b: i32) -> i32 {
        return ((((*this).v) + (a)) + (b));
    }
    pub unsafe fn operator_comma(this: *const Self, o: *const S) -> S {
        return S {
            v: ((((*this).v) * (10)) + ((*o).v)),
        };
    }
    pub unsafe fn conversion_function_5(this: LvalueRefUnsafe<Const<S>>, __return: *mut i32) {
        let this = this.as_ptr() as *mut S;
        __return.write((*this).v);
        return;
    }
    pub unsafe fn conversion_function_6(this: LvalueRefUnsafe<Const<S>>, __return: *mut bool) {
        let this = this.as_ptr() as *mut S;
        __return.write((((*this).v) != (0)));
        return;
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
    assert!(((unsafe { S::operator_call_1(&raw const s,) }) == (3)));
    assert!(((unsafe { S::operator_call_2(&raw const s, 1,) }) == (4)));
    assert!(((unsafe { S::operator_call_3(&raw const s, 1, 2,) }) == (6)));
    assert!((((unsafe { S::operator_comma(&raw const s, &t,) }).v) == (34)));
    let mut i: i32 = {
        let mut __v: i32 = ZeroInitializationUnsafe::zero_init();
        S::conversion_function_5(<LvalueRefUnsafe<Const<S>>>::bind(&mut s), &raw mut __v);
        __v
    };
    assert!(((i) == (3)));
    assert!(
        ((({
            let mut __v: i32 = ZeroInitializationUnsafe::zero_init();
            S::conversion_function_5(<LvalueRefUnsafe<Const<S>>>::bind(&mut s), &raw mut __v);
            __v
        }) + (1))
            == (4))
    );
    if {
        let mut __v: bool = ZeroInitializationUnsafe::zero_init();
        S::conversion_function_6(<LvalueRefUnsafe<Const<S>>>::bind(&mut s), &raw mut __v);
        __v
    } {
        assert!({
            let mut __v: bool = ZeroInitializationUnsafe::zero_init();
            S::conversion_function_6(<LvalueRefUnsafe<Const<S>>>::bind(&mut s), &raw mut __v);
            __v
        });
    } else {
        assert!(false);
    }
    let mut z: S = S { v: 0 };
    assert!({
        let mut __v: bool = ZeroInitializationUnsafe::zero_init();
        S::conversion_function_6(<LvalueRefUnsafe<Const<S>>>::bind(&mut s), &raw mut __v);
        __v
    });
    assert!(
        !({
            let mut __v: bool = ZeroInitializationUnsafe::zero_init();
            S::conversion_function_6(<LvalueRefUnsafe<Const<S>>>::bind(&mut z), &raw mut __v);
            __v
        })
    );
    assert!(
        ({
            let mut __v: bool = ZeroInitializationUnsafe::zero_init();
            S::conversion_function_6(<LvalueRefUnsafe<Const<S>>>::bind(&mut s), &raw mut __v);
            __v
        }) && (!({
            let mut __v: bool = ZeroInitializationUnsafe::zero_init();
            S::conversion_function_6(<LvalueRefUnsafe<Const<S>>>::bind(&mut z), &raw mut __v);
            __v
        }))
    );
    let mut st: Static = <Static>::default();
    assert!(((unsafe { Static::operator_call(6, 7,) }) == (42)));
    assert!(((unsafe { S::operator_call_1(&S { v: 5 },) }) == (5)));
    assert!(((unsafe { S::operator_call_3(&S { v: 5 }, 1, 1,) }) == (7)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
