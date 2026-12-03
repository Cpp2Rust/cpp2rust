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
    CppFromUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct S {
    pub v: i32,
}
impl ConversionFunctionUnsafe<libc::c_char, LvalueRefUnsafe<Const<S>>> for S {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<S>>, to: *mut libc::c_char) {
        let this = unsafe { &*(this.as_ptr() as *const S) };
        to.write((this.v as libc::c_char));
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<libc::c_char, LvalueRefUnsafe<Const<S>>> for S {}
impl ConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<S>>> for S {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<S>>, to: *mut u8) {
        let this = unsafe { &*(this.as_ptr() as *const S) };
        to.write((((this.v) + (1)) as u8));
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<S>>> for S {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct T {
    pub v: i32,
}
impl T {
    pub unsafe fn to_i64_2(&self) -> i64 {
        return (((self.v) + (1)) as i64);
    }
}
impl ConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut i64) {
        let this = unsafe { &*(this.as_ptr() as *const T) };
        to.write((this.v as i64));
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<T>>> for T {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = S { v: 65 };
    let mut a: libc::c_char = {
        let mut __v: libc::c_char = (0 as libc::c_char);
        <S as ConversionFunctionUnsafe<libc::c_char , LvalueRefUnsafe<Const<S >>>>::conversion_function(<LvalueRefUnsafe<Const<S >>>::bind(& mut s ), &mut __v);
        __v
    };
    let mut b: u8 = {
        let mut __v: u8 = 0_u8;
        <S as ConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<S>>>>::conversion_function(
            <LvalueRefUnsafe<Const<S>>>::bind(&mut s),
            &mut __v,
        );
        __v
    };
    assert!(((a as i32) == (('A' as libc::c_char) as i32)));
    assert!(((b as i32) == ((66 as u8) as i32)));
    assert!(
        ((({
            let mut __v: libc::c_char = (0 as libc::c_char);
            <S as ConversionFunctionUnsafe<libc::c_char , LvalueRefUnsafe<Const<S >>>>::conversion_function(<LvalueRefUnsafe<Const<S >>>::bind(& mut s ), &mut __v);
            __v
        } as i32)
            + ({
                let mut __v: u8 = 0_u8;
                <S as ConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<S>>>>::conversion_function(
                    <LvalueRefUnsafe<Const<S>>>::bind(&mut s),
                    &mut __v,
                );
                __v
            } as i32))
            == (131))
    );
    let mut t: T = T { v: 3 };
    let mut c: i64 = {
        let mut __v: i64 = 0_i64;
        <T as ConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<T>>>>::conversion_function(
            <LvalueRefUnsafe<Const<T>>>::bind(&mut t),
            &mut __v,
        );
        __v
    };
    let mut d: i64 = (unsafe { T::to_i64_2(&t) });
    assert!(((c) == (3_i64)));
    assert!(((d) == (4_i64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
