extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut ctorCount_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copyCount_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut dtorCount_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut useCount_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct LifetimeTracked {
    pub uses: i32,
}
impl LifetimeTracked {
    pub unsafe fn reset() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_1)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_3)) = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_3))
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_1))
        };
    }
    pub unsafe fn use_(this: *const Self) {
        (*(&raw const (*this).uses).cast_mut()).prefix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_3)).prefix_inc();
    }
}
impl ConstructibleFromUnsafe<()> for LifetimeTracked {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)).prefix_inc();
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for LifetimeTracked {
    unsafe fn constructor(this: *mut Self, (_a0,): (LvalueRefUnsafe<Const<LifetimeTracked>>,)) {
        let _a0 = (_a0.as_ptr() as *const LifetimeTracked);
        (&raw mut (*this).uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_1)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for LifetimeTracked {}
impl ConvertibleToUnsafe<LifetimeTracked> for LvalueRefUnsafe<Const<LifetimeTracked>> {}
impl DestructibleUnsafe for LifetimeTracked {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)).prefix_inc();
    }
}
pub static mut matching_case_runs_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut other_case_runs_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut dtorCount_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    pub value: i32,
}
impl
    ConversionFunctionUnsafe<
        i32,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut i32,
    ) {
        let this =
            this.as_ptr() as *mut p2_condition_variable_lives_for_whole_statement_ConvertsToInt;
        to.write((*this).value);
        return;
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        i32,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunctionUnsafe<
        bool,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut bool,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                &raw mut __v,
            );
            <i32 as ConversionFunctionUnsafe<bool>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        bool,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunctionUnsafe<
        i8,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut i8,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                &raw mut __v,
            );
            <i32 as ConversionFunctionUnsafe<i8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        i8,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunctionUnsafe<
        u8,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut u8,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                &raw mut __v,
            );
            <i32 as ConversionFunctionUnsafe<u8>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        u8,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunctionUnsafe<
        i16,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut i16,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                &raw mut __v,
            );
            <i32 as ConversionFunctionUnsafe<i16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        i16,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunctionUnsafe<
        u16,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut u16,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                &raw mut __v,
            );
            <i32 as ConversionFunctionUnsafe<u16>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        u16,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunctionUnsafe<
        u32,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut u32,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                &raw mut __v,
            );
            <i32 as ConversionFunctionUnsafe<u32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        u32,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunctionUnsafe<
        i64,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut i64,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                &raw mut __v,
            );
            <i32 as ConversionFunctionUnsafe<i64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        i64,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunctionUnsafe<
        u64,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut u64,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                &raw mut __v,
            );
            <i32 as ConversionFunctionUnsafe<u64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        u64,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunctionUnsafe<
        i128,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut i128,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                &raw mut __v,
            );
            <i32 as ConversionFunctionUnsafe<i128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        i128,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunctionUnsafe<
        u128,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut u128,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                &raw mut __v,
            );
            <i32 as ConversionFunctionUnsafe<u128>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        u128,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunctionUnsafe<
        isize,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut isize,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                &raw mut __v,
            );
            <i32 as ConversionFunctionUnsafe<isize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        isize,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunctionUnsafe<
        usize,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut usize,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                &raw mut __v,
            );
            <i32 as ConversionFunctionUnsafe<usize>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        usize,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunctionUnsafe<
        f32,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut f32,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                &raw mut __v,
            );
            <i32 as ConversionFunctionUnsafe<f32>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        f32,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl
    ConversionFunctionUnsafe<
        f64,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
        to: *mut f64,
    ) {
        unsafe {
            let mut __v: i32 = 0_i32;
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(
                this,
                &raw mut __v,
            );
            <i32 as ConversionFunctionUnsafe<f64>>::conversion_function(
                LvalueRefUnsafe::bind(&raw const __v),
                to,
            );
        }
    }
}
impl
    ImplicitConversionFunctionUnsafe<
        f64,
        LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>>,
    > for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
}
impl DestructibleUnsafe for p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6)).prefix_inc();
    }
}
pub unsafe fn test_7() {
    {
        let mut selector: p2_condition_variable_lives_for_whole_statement_ConvertsToInt =
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt { value: 2 };
        let _dtor_selector = std::mem::DropGuard::new(&raw mut selector, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
        'switch: {
            match {
                {
                    let mut __v: i32 = 0_i32;
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::conversion_function(LvalueRefUnsafe::bind(& mut selector ), &raw mut __v);
                    __v
                }
            } {
                __v if __v == 2 => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut matching_case_runs_4))
                        .prefix_inc();
                    assert!(((selector.value) == (2)));
                    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6)) == (0)));
                    break 'switch;
                }
                _ => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut other_case_runs_5))
                        .prefix_inc();
                    break 'switch;
                }
            }
        }
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut matching_case_runs_4)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut other_case_runs_5)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6)) == (1)));
}
pub static mut matching_case_runs_8: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut other_case_runs_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn test_10() {
    (unsafe { LifetimeTracked::reset() });
    let mut selector: i32 = 9;
    {
        object_unsafe!(guard, LifetimeTracked);
        let mut selector: i32 = 2;
        'switch: {
            match { selector } {
                __v if __v == 2 => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut matching_case_runs_8))
                        .prefix_inc();
                    (unsafe { LifetimeTracked::use_(&raw const guard) });
                    assert!(((guard.uses) == (1)));
                    assert!(((selector) == (2)));
                    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (0)));
                    break 'switch;
                }
                _ => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut other_case_runs_9))
                        .prefix_inc();
                    break 'switch;
                }
            }
        }
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut matching_case_runs_8)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut other_case_runs_9)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (1)));
    assert!(((selector) == (9)));
}
pub unsafe fn classify_11(mut x: i32) -> i32 {
    let mut r: i32 = 0;
    'switch: {
        match { x } {
            __v if __v == 1 => {
                std::hint::cold_path();
                return -1_i32;
            }
            __v if __v == 2 => {
                r = 2;
                break 'switch;
            }
            __v if __v == 3 => {
                std::hint::cold_path();
                r = 3;
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    'loop_: while ((x.postfix_dec()) > (0)) {
        std::hint::cold_path();
        {
            r += 10;
        };
    }
    return r;
}
pub unsafe fn test_12() {
    assert!(((unsafe { classify_11(1,) }) == (-1_i32)));
    assert!(((unsafe { classify_11(2,) }) == (22)));
    assert!(((unsafe { classify_11(3,) }) == (33)));
    assert!(((unsafe { classify_11(0,) }) == (0)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_12() });
    (unsafe { test_7() });
    (unsafe { test_10() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ctorCount_0);
    std::cell::LazyCell::force(&*&raw const copyCount_1);
    std::cell::LazyCell::force(&*&raw const dtorCount_2);
    std::cell::LazyCell::force(&*&raw const useCount_3);
    std::cell::LazyCell::force(&*&raw const matching_case_runs_4);
    std::cell::LazyCell::force(&*&raw const other_case_runs_5);
    std::cell::LazyCell::force(&*&raw const dtorCount_6);
    std::cell::LazyCell::force(&*&raw const matching_case_runs_8);
    std::cell::LazyCell::force(&*&raw const other_case_runs_9);
}
