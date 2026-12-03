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
pub static mut then_runs_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut else_runs_5: std::cell::LazyCell<i32> =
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
pub struct p1_1_condition_variable_visible_in_else_ConvertsToBool {
    pub value: i32,
}
impl
    ConversionFunctionUnsafe<
        bool,
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut bool,
    ) {
        let this = this.as_ptr() as *mut p1_1_condition_variable_visible_in_else_ConvertsToBool;
        to.write((((*this).value) != (0)));
        return;
    }
}
impl
    ConversionFunctionUnsafe<
        i8,
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut i8,
    ) {
        unsafe {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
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
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut u8,
    ) {
        unsafe {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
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
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut i16,
    ) {
        unsafe {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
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
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut u16,
    ) {
        unsafe {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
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
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut i32,
    ) {
        unsafe {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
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
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut u32,
    ) {
        unsafe {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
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
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut i64,
    ) {
        unsafe {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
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
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut u64,
    ) {
        unsafe {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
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
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut i128,
    ) {
        unsafe {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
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
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut u128,
    ) {
        unsafe {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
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
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut isize,
    ) {
        unsafe {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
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
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut usize,
    ) {
        unsafe {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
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
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut f32,
    ) {
        unsafe {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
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
        LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
    > for p1_1_condition_variable_visible_in_else_ConvertsToBool
{
    unsafe fn conversion_function(
        this: LvalueRefUnsafe<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool>>,
        to: *mut f64,
    ) {
        unsafe {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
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
impl DestructibleUnsafe for p1_1_condition_variable_visible_in_else_ConvertsToBool {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6)).prefix_inc();
    }
}
pub unsafe fn test_7() {
    {
        let mut condition: p1_1_condition_variable_visible_in_else_ConvertsToBool =
            p1_1_condition_variable_visible_in_else_ConvertsToBool { value: 0 };
        let _dtor_condition = std::mem::DropGuard::new(&raw mut condition, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
        if {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
                LvalueRefUnsafe::bind(&mut condition),
                &raw mut __v,
            );
            __v
        } {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut then_runs_4)).prefix_inc();
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_5)).prefix_inc();
            assert!(((condition.value) == (0)));
            assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6)) == (0)));
        }
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut then_runs_4)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_5)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6)) == (1)));
    {
        let mut condition: p1_1_condition_variable_visible_in_else_ConvertsToBool =
            p1_1_condition_variable_visible_in_else_ConvertsToBool { value: 6 };
        let _dtor_condition = std::mem::DropGuard::new(&raw mut condition, |__p| unsafe {
            DestructibleUnsafe::destroy(__p)
        });
        if {
            let mut __v: bool = false;
            p1_1_condition_variable_visible_in_else_ConvertsToBool::conversion_function(
                LvalueRefUnsafe::bind(&mut condition),
                &raw mut __v,
            );
            __v
        } {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut then_runs_4)).prefix_inc();
            assert!(((condition.value) == (6)));
            assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6)) == (1)));
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_5)).prefix_inc();
        }
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut then_runs_4)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_5)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6)) == (2)));
}
pub unsafe fn test_8() {
    let mut index: i32 = 42;
    let mut iterations: i32 = 0;
    let mut sum: i32 = 0;
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (3)) {
            'for_body: {
                iterations.prefix_inc();
                sum += index;
            }
            index.prefix_inc();
        }
    }
    assert!(((iterations) == (3)));
    assert!(((sum) == (3)));
    assert!(((index) == (42)));
}
pub unsafe fn test_9() {
    (unsafe { LifetimeTracked::reset() });
    object_unsafe!(scoped, LifetimeTracked);
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (1)));
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (3)) {
            'for_body: {
                object_unsafe!(scoped, LifetimeTracked);
            }
            index.prefix_inc();
        }
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (4)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (3)));
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (4)) {
        object_unsafe!(scoped, LifetimeTracked);
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (4)));
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (0)) {
    } else {
        object_unsafe!(scoped, LifetimeTracked);
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (6)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (5)));
    (unsafe { LifetimeTracked::use_(&raw const scoped) });
    assert!(((scoped.uses) == (1)));
}
pub unsafe fn test_10() {
    let mut depth: i32 = 1;
    let mut outermost: *mut i32 = (&mut depth as *mut i32);
    {
        let mut depth: i32 = 2;
        (*outermost) += 10;
        assert!(((depth) == (2)));
        {
            let mut depth: i32 = 3;
            (*outermost) += 100;
            assert!(((depth) == (3)));
        }
        assert!(((depth) == (2)));
    }
    assert!(((depth) == (111)));
}
pub unsafe fn test_11() {
    (unsafe { LifetimeTracked::reset() });
    object_unsafe!(tracked, LifetimeTracked);
    {
        object_unsafe!(tracked, LifetimeTracked);
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (2)));
        (unsafe { LifetimeTracked::use_(&raw const tracked) });
        assert!(((tracked.uses) == (1)));
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (0)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (1)));
    assert!(((tracked.uses) == (0)));
    (unsafe { LifetimeTracked::use_(&raw const tracked) });
    assert!(((tracked.uses) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_3)) == (2)));
}
pub unsafe fn test_12() {
    let mut outer_iterations: i32 = 0;
    let mut inner_iterations: i32 = 0;
    let mut sum: i32 = 0;
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (2)) {
            'for_body: {
                {
                    let mut index: i32 = 10;
                    'loop_: while ((index) < (13)) {
                        'for_body: {
                            inner_iterations.prefix_inc();
                            sum += index;
                        }
                        index.prefix_inc();
                    }
                }
            }
            {
                index.prefix_inc();
                outer_iterations.prefix_inc()
            };
        }
    }
    assert!(((outer_iterations) == (2)));
    assert!(((inner_iterations) == (6)));
    assert!(((sum) == (66)));
}
pub static mut inner_then_runs_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut inner_else_runs_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut outer_else_runs_15: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn test_16() {
    {
        let mut choice: i32 = 4;
        if (choice != 0) {
            {
                let mut choice: i32 = 0;
                if (choice != 0) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut inner_then_runs_13))
                        .prefix_inc();
                } else {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut inner_else_runs_14))
                        .prefix_inc();
                    assert!(((choice) == (0)));
                }
            }
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut outer_else_runs_15)).prefix_inc();
            assert!(((choice) == (0)));
        }
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut inner_then_runs_13)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut inner_else_runs_14)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut outer_else_runs_15)) == (0)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_7() });
    (unsafe { test_8() });
    (unsafe { test_9() });
    (unsafe { test_10() });
    (unsafe { test_11() });
    (unsafe { test_12() });
    (unsafe { test_16() });
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ctorCount_0);
    std::cell::LazyCell::force(&*&raw const copyCount_1);
    std::cell::LazyCell::force(&*&raw const dtorCount_2);
    std::cell::LazyCell::force(&*&raw const useCount_3);
    std::cell::LazyCell::force(&*&raw const then_runs_4);
    std::cell::LazyCell::force(&*&raw const else_runs_5);
    std::cell::LazyCell::force(&*&raw const dtorCount_6);
    std::cell::LazyCell::force(&*&raw const inner_then_runs_13);
    std::cell::LazyCell::force(&*&raw const inner_else_runs_14);
    std::cell::LazyCell::force(&*&raw const outer_else_runs_15);
}
