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
)]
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
    CppFromUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn operator_call_1(&self) -> i32 {
        return self.v;
    }
    pub unsafe fn operator_call_2(&self, mut a: i32) -> i32 {
        return ((self.v) + (a));
    }
    pub unsafe fn operator_call_3(&self, mut a: i32, mut b: i32) -> i32 {
        return (((self.v) + (a)) + (b));
    }
    pub unsafe fn operator_comma(&self, o: *const S) -> S {
        return S {
            v: (((self.v) * (10)) + ((*o).v)),
        };
    }
}
impl ConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<S>>> for S {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<S>>, to: *mut i32) {
        let this = unsafe { &*(this.as_ptr() as *const S) };
        to.write(this.v);
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<S>>> for S {}
impl ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<S>>> for S {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<S>>, to: *mut bool) {
        let this = unsafe { &*(this.as_ptr() as *const S) };
        to.write(((this.v) != (0)));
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
    assert!(((unsafe { S::operator_call_1(&s,) }) == (3)));
    assert!(((unsafe { S::operator_call_2(&s, 1,) }) == (4)));
    assert!(((unsafe { S::operator_call_3(&s, 1, 2,) }) == (6)));
    assert!((((unsafe { S::operator_comma(&s, &t,) }).v) == (34)));
    let mut i: i32 = {
        let mut __v: i32 = 0_i32;
        <S as ConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<S>>>>::conversion_function(
            <LvalueRefUnsafe<Const<S>>>::bind(&mut s),
            &mut __v,
        );
        __v
    };
    assert!(((i) == (3)));
    assert!(
        ((({
            let mut __v: i32 = 0_i32;
            <S as ConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<S>>>>::conversion_function(
                <LvalueRefUnsafe<Const<S>>>::bind(&mut s),
                &mut __v,
            );
            __v
        }) + (1))
            == (4))
    );
    if {
        let mut __v: bool = false;
        <S as ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<S>>>>::conversion_function(
            <LvalueRefUnsafe<Const<S>>>::bind(&mut s),
            &mut __v,
        );
        __v
    } {
        assert!({
            let mut __v: bool = false;
            <S as ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<S>>>>::conversion_function(
                <LvalueRefUnsafe<Const<S>>>::bind(&mut s),
                &mut __v,
            );
            __v
        });
    } else {
        assert!(false);
    }
    let mut z: S = S { v: 0 };
    assert!({
        let mut __v: bool = false;
        <S as ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<S>>>>::conversion_function(
            <LvalueRefUnsafe<Const<S>>>::bind(&mut s),
            &mut __v,
        );
        __v
    });
    assert!(
        !({
            let mut __v: bool = false;
            <S as ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<S>>>>::conversion_function(
                <LvalueRefUnsafe<Const<S>>>::bind(&mut z),
                &mut __v,
            );
            __v
        })
    );
    assert!(
        ({
            let mut __v: bool = false;
            <S as ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<S>>>>::conversion_function(
                <LvalueRefUnsafe<Const<S>>>::bind(&mut s),
                &mut __v,
            );
            __v
        }) && (!({
            let mut __v: bool = false;
            <S as ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<S>>>>::conversion_function(
                <LvalueRefUnsafe<Const<S>>>::bind(&mut z),
                &mut __v,
            );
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
