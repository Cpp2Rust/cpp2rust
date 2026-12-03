extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut ctorCount_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut dtorCount_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct p2_condition_variable_created_each_iteration_ConvertsToBool {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)>
    for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn constructor(this: *mut Self, (mut value,): (i32,)) {
        (&raw mut (*this).value).write(value);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)).prefix_inc();
    }
}
impl ConvertibleToUnsafe<p2_condition_variable_created_each_iteration_ConvertsToBool> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)>
    for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p2_condition_variable_created_each_iteration_ConvertsToBool as ConstructibleFromUnsafe<(i32 ,)>>::constructor(this, (copy_constructed_unsafe(src.as_const_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p2_condition_variable_created_each_iteration_ConvertsToBool>
    for LvalueRefUnsafe<Const<i32>>
{
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)>
    for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p2_condition_variable_created_each_iteration_ConvertsToBool as ConstructibleFromUnsafe<(i32 ,)>>::constructor(this, (move_constructed_unsafe(src.as_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p2_condition_variable_created_each_iteration_ConvertsToBool>
    for RvalueRefUnsafe<i32>
{
}
impl DestructibleUnsafe for p2_condition_variable_created_each_iteration_ConvertsToBool {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_1)).prefix_inc();
    }
}
impl
    ConversionFunctionUnsafe<
        bool,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut bool,
    ) {
        let this =
            this.as_ptr() as *mut p2_condition_variable_created_each_iteration_ConvertsToBool;
        to.write((((*this).value) != (0)));
        return;
    }
}
impl
    ConversionFunctionUnsafe<
        i8,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut i8,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<i8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        u8,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut u8,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<u8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        i16,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut i16,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<i16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        u16,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut u16,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<u16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        i32,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut i32,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<i32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        u32,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut u32,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<u32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        i64,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut i64,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<i64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        u64,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut u64,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<u64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        i128,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut i128,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<i128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        u128,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut u128,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<u128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        isize,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut isize,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<isize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        usize,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut usize,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<usize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        f32,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut f32,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<f32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        f64,
        LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
    > for p2_condition_variable_created_each_iteration_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool>>,
        to: *mut f64,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<f64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
pub unsafe fn test_2() {
    let mut remaining: i32 = 2;
    let mut iterations: i32 = 0;
    'loop_: loop {
        object_unsafe!(
            condition,
            p2_condition_variable_created_each_iteration_ConvertsToBool,
            (i32,),
            (remaining,)
        );
        if !({
            let mut __v: bool = false;
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(
                LvalueRefUnsafe::bind(&mut condition),
                &raw mut __v,
            );
            __v
        }) {
            break;
        }
        iterations.prefix_inc();
        assert!(((condition.value) == (remaining)));
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (iterations)));
        assert!(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_1)) == ((iterations) - (1)))
        );
        remaining.prefix_dec();
    }
    assert!(((iterations) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (3)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_1)) == (3)));
}
pub static mut ctorCount_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut dtorCount_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct p2_continue_destroys_condition_variable_ConvertsToBool {
    pub value: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p2_continue_destroys_condition_variable_ConvertsToBool {
    unsafe fn constructor(this: *mut Self, (mut value,): (i32,)) {
        (&raw mut (*this).value).write(value);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_3)).prefix_inc();
    }
}
impl ConvertibleToUnsafe<p2_continue_destroys_condition_variable_ConvertsToBool> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)>
    for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p2_continue_destroys_condition_variable_ConvertsToBool as ConstructibleFromUnsafe<(
                i32,
            )>>::constructor(this, (copy_constructed_unsafe(src.as_const_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p2_continue_destroys_condition_variable_ConvertsToBool>
    for LvalueRefUnsafe<Const<i32>>
{
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)>
    for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p2_continue_destroys_condition_variable_ConvertsToBool as ConstructibleFromUnsafe<(
                i32,
            )>>::constructor(this, (move_constructed_unsafe(src.as_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p2_continue_destroys_condition_variable_ConvertsToBool>
    for RvalueRefUnsafe<i32>
{
}
impl DestructibleUnsafe for p2_continue_destroys_condition_variable_ConvertsToBool {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_4)).prefix_inc();
    }
}
impl
    ConversionFunctionUnsafe<
        bool,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut bool,
    ) {
        let this = this.as_ptr() as *mut p2_continue_destroys_condition_variable_ConvertsToBool;
        to.write((((*this).value) != (0)));
        return;
    }
}
impl
    ConversionFunctionUnsafe<
        i8,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut i8,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<i8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        u8,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut u8,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<u8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        i16,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut i16,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<i16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        u16,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut u16,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<u16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        i32,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut i32,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<i32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        u32,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut u32,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<u32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        i64,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut i64,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<i64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        u64,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut u64,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<u64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        i128,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut i128,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<i128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        u128,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut u128,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<u128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        isize,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut isize,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<isize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        usize,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut usize,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<usize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        f32,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut f32,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<f32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ConversionFunctionUnsafe<
        f64,
        LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
    > for p2_continue_destroys_condition_variable_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool>>,
        to: *mut f64,
    ) {
        unsafe {
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                this,
                &raw mut __v,
            );
            <bool as ConversionFunctionUnsafe<f64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
pub unsafe fn test_5() {
    let mut remaining: i32 = 3;
    let mut continued: i32 = 0;
    let mut completed: i32 = 0;
    'loop_: loop {
        object_unsafe!(
            condition,
            p2_continue_destroys_condition_variable_ConvertsToBool,
            (i32,),
            (remaining,)
        );
        if !({
            let mut __v: bool = false;
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(
                LvalueRefUnsafe::bind(&mut condition),
                &raw mut __v,
            );
            __v
        }) {
            break;
        }
        remaining.prefix_dec();
        if ((condition.value) == (3)) {
            continued.prefix_inc();
            continue 'loop_;
        }
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_3)) == (2)));
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_4)) == (1)));
        completed.prefix_inc();
        break;
    }
    assert!(((continued) == (1)));
    assert!(((completed) == (1)));
    assert!(((remaining) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_3)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_4)) == (2)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_2() });
    (unsafe { test_5() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ctorCount_0);
    std::cell::LazyCell::force(&*&raw const dtorCount_1);
    std::cell::LazyCell::force(&*&raw const ctorCount_3);
    std::cell::LazyCell::force(&*&raw const dtorCount_4);
}
