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
pub struct S {
    pub v: i32,
}
impl ConversionFunctionUnsafe<libc::c_char, LvalueRefUnsafe<Const<S>>> for S {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<S>>, to: *mut libc::c_char) {
        let this = this.as_ptr() as *mut S;
        to.write(((*this).v as libc::c_char));
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<libc::c_char, LvalueRefUnsafe<Const<S>>> for S {}
impl ConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<S>>> for S {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<S>>, to: *mut u8) {
        let this = this.as_ptr() as *mut S;
        to.write(((((*this).v) + (1)) as u8));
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
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct T {
    pub v: i32,
}
impl T {
    pub unsafe fn to_i64_2(this: *const Self) -> i64 {
        return ((((*this).v) + (1)) as i64);
    }
}
impl ConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut i64) {
        let this = this.as_ptr() as *mut T;
        to.write(((*this).v as i64));
        return;
    }
}
impl ImplicitConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<T>>> for T {}
impl ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut bool) {
        unsafe {
            let mut __v: i64 = 0_i64;
            T::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<bool>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<T>>> for T {}
impl ConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut i8) {
        unsafe {
            let mut __v: i64 = 0_i64;
            T::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<i8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<T>>> for T {}
impl ConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut u8) {
        unsafe {
            let mut __v: i64 = 0_i64;
            T::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<T>>> for T {}
impl ConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut i16) {
        unsafe {
            let mut __v: i64 = 0_i64;
            T::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<i16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<T>>> for T {}
impl ConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut u16) {
        unsafe {
            let mut __v: i64 = 0_i64;
            T::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<T>>> for T {}
impl ConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut i32) {
        unsafe {
            let mut __v: i64 = 0_i64;
            T::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<i32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i32, LvalueRefUnsafe<Const<T>>> for T {}
impl ConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut u32) {
        unsafe {
            let mut __v: i64 = 0_i64;
            T::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<T>>> for T {}
impl ConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut u64) {
        unsafe {
            let mut __v: i64 = 0_i64;
            T::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<T>>> for T {}
impl ConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut i128) {
        unsafe {
            let mut __v: i64 = 0_i64;
            T::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<i128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<T>>> for T {}
impl ConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut u128) {
        unsafe {
            let mut __v: i64 = 0_i64;
            T::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<u128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<T>>> for T {}
impl ConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut isize) {
        unsafe {
            let mut __v: i64 = 0_i64;
            T::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<isize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<T>>> for T {}
impl ConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut usize) {
        unsafe {
            let mut __v: i64 = 0_i64;
            T::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<usize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<T>>> for T {}
impl ConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut f32) {
        unsafe {
            let mut __v: i64 = 0_i64;
            T::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<f32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<T>>> for T {}
impl ConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<T>>> for T {
    unsafe fn conversion_function(this: LvalueRefUnsafe<Const<T>>, to: *mut f64) {
        unsafe {
            let mut __v: i64 = 0_i64;
            T::conversion_function(this, &raw mut __v);
            <i64 as ConversionFunctionUnsafe<f64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ImplicitConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<T>>> for T {}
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
        S::conversion_function(LvalueRefUnsafe::bind(&mut s), &raw mut __v);
        __v
    };
    let mut b: u8 = {
        let mut __v: u8 = 0_u8;
        S::conversion_function(LvalueRefUnsafe::bind(&mut s), &raw mut __v);
        __v
    };
    assert!(((a as i32) == (('A' as libc::c_char) as i32)));
    assert!(((b as i32) == ((66 as u8) as i32)));
    assert!(
        ((({
            let mut __v: libc::c_char = (0 as libc::c_char);
            S::conversion_function(LvalueRefUnsafe::bind(&mut s), &raw mut __v);
            __v
        } as i32)
            + ({
                let mut __v: u8 = 0_u8;
                S::conversion_function(LvalueRefUnsafe::bind(&mut s), &raw mut __v);
                __v
            } as i32))
            == (131))
    );
    let mut t: T = T { v: 3 };
    let mut c: i64 = {
        let mut __v: i64 = 0_i64;
        T::conversion_function(LvalueRefUnsafe::bind(&mut t), &raw mut __v);
        __v
    };
    let mut d: i64 = (unsafe { T::to_i64_2(&raw const t) });
    assert!(((c) == (3_i64)));
    assert!(((d) == (4_i64)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
