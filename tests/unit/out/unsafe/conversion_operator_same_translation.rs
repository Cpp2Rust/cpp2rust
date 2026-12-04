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
#[conversion_function(conversion_function_1, libc::c_char, const_lvalue_ref)]
#[conversion_function(conversion_function_2, u8, const_lvalue_ref)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn conversion_function_1(
        this: LvalueRefUnsafe<Const<S>>,
        __return: *mut libc::c_char,
    ) {
        let this = this.as_ptr() as *mut S;
        __return.write(((*this).v as libc::c_char));
        return;
    }
    pub unsafe fn conversion_function_2(this: LvalueRefUnsafe<Const<S>>, __return: *mut u8) {
        let this = this.as_ptr() as *mut S;
        __return.write(((((*this).v) + (1)) as u8));
        return;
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
#[conversion_function(conversion_function_1, i64, const_lvalue_ref)]
#[conversion_function(conversion_function_2, i64, const_lvalue_ref)]
pub struct T {
    pub v: i32,
}
impl T {
    pub unsafe fn conversion_function_1(this: LvalueRefUnsafe<Const<T>>, __return: *mut i64) {
        let this = this.as_ptr() as *mut T;
        __return.write(((*this).v as i64));
        return;
    }
    pub unsafe fn conversion_function_2(this: LvalueRefUnsafe<Const<T>>, __return: *mut i64) {
        let this = this.as_ptr() as *mut T;
        __return.write(((((*this).v) + (1)) as i64));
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
    let mut s: S = S { v: 65 };
    let mut a: libc::c_char = {
        let mut __v: libc::c_char = ZeroInitializationUnsafe::zero_init();
        S::conversion_function_1(<LvalueRefUnsafe<Const<S>>>::bind(&mut s), &raw mut __v);
        __v
    };
    let mut b: u8 = {
        let mut __v: u8 = ZeroInitializationUnsafe::zero_init();
        S::conversion_function_2(<LvalueRefUnsafe<Const<S>>>::bind(&mut s), &raw mut __v);
        __v
    };
    assert!(((a as i32) == (('A' as libc::c_char) as i32)));
    assert!(((b as i32) == ((66 as u8) as i32)));
    assert!(
        ((({
            let mut __v: libc::c_char = ZeroInitializationUnsafe::zero_init();
            S::conversion_function_1(<LvalueRefUnsafe<Const<S>>>::bind(&mut s), &raw mut __v);
            __v
        } as i32)
            + ({
                let mut __v: u8 = ZeroInitializationUnsafe::zero_init();
                S::conversion_function_2(<LvalueRefUnsafe<Const<S>>>::bind(&mut s), &raw mut __v);
                __v
            } as i32))
            == (131))
    );
    let mut t: T = T { v: 3 };
    let mut c: i64 = {
        let mut __v: i64 = ZeroInitializationUnsafe::zero_init();
        T::conversion_function_1(<LvalueRefUnsafe<Const<T>>>::bind(&mut t), &raw mut __v);
        __v
    };
    let mut d: i64 = {
        let mut __v: i64 = ZeroInitializationUnsafe::zero_init();
        T::conversion_function_2(<LvalueRefUnsafe<Const<T>>>::bind(&mut t), &raw mut __v);
        __v
    };
    assert!(((c) == (3_i64)));
    assert!(((d) == (4_i64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
