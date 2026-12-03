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
)]
pub struct p1_constructible_from_Meters {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p1_constructible_from_Meters {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).value).write(v);
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for p1_constructible_from_Meters {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p1_constructible_from_Meters as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for p1_constructible_from_Meters {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p1_constructible_from_Meters as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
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
        let this = this.as_ptr() as *mut p1_constructible_from_Ratio;
        to.write((((*this).numerator) / ((*this).denominator)));
        return;
    }
}
impl ConversionFunctionUnsafe<bool, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut bool,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_constructible_from_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<bool>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<i8, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut i8,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_constructible_from_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u8, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut u8,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_constructible_from_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<i16, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut i16,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_constructible_from_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u16, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut u16,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_constructible_from_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u32, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut u32,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_constructible_from_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<i64, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut i64,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_constructible_from_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u64, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut u64,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_constructible_from_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<i128, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut i128,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_constructible_from_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<i128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<u128, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut u128,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_constructible_from_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<u128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<isize, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut isize,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_constructible_from_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<isize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<usize, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut usize,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_constructible_from_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<usize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<f32, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut f32,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_constructible_from_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<f32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl ConversionFunctionUnsafe<f64, LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>>
    for p1_constructible_from_Ratio
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,
        to: *mut f64,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p1_constructible_from_Ratio::conversion_function(this, &raw mut __v);
            <i32 as ConversionFunctionUnsafe<f64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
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
        object_unsafe!(
            __first,
            p1_constructible_from_Meters,
            (LvalueRefUnsafe<Const<i32>>,),
            (LvalueRefUnsafe::<Const<i32>>::bind(&raw const source.0),)
        );
        object_unsafe!(
            __second,
            i32,
            (LvalueRefUnsafe<Const<p1_constructible_from_Ratio>>,),
            (LvalueRefUnsafe::<Const<p1_constructible_from_Ratio>>::bind(
                &raw const source.1
            ),)
        );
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
pub struct p1_copy_constructible_NonConstCopy {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p1_copy_constructible_NonConstCopy {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).value).write(v);
    }
}
impl ConvertibleToUnsafe<p1_copy_constructible_NonConstCopy> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)>
    for p1_copy_constructible_NonConstCopy
{
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p1_copy_constructible_NonConstCopy as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p1_copy_constructible_NonConstCopy> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for p1_copy_constructible_NonConstCopy {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p1_copy_constructible_NonConstCopy as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<p1_copy_constructible_NonConstCopy> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<p1_copy_constructible_NonConstCopy>,)>
    for p1_copy_constructible_NonConstCopy
{
    unsafe fn constructor(
        this: *mut Self,
        (other,): (LvalueRefUnsafe<p1_copy_constructible_NonConstCopy>,),
    ) {
        let other = (other.as_ptr() as *mut p1_copy_constructible_NonConstCopy);
        (&raw mut (*this).value).write((((*other).value) + (1)));
    }
}
impl ConvertibleToUnsafe<p1_copy_constructible_NonConstCopy>
    for LvalueRefUnsafe<p1_copy_constructible_NonConstCopy>
{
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
    object_unsafe!(original, p1_copy_constructible_NonConstCopy, (i32,), (1,));
    object_unsafe!(
        copy,
        p1_copy_constructible_NonConstCopy,
        (LvalueRefUnsafe<p1_copy_constructible_NonConstCopy>,),
        (LvalueRefUnsafe::bind(&mut original),)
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
