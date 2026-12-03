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
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
#[constructor(value(i32))]
#[conversion_function(bool, const_lvalue_ref, explicit)]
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
            p2_condition_variable_created_each_iteration_ConvertsToBool::conversion_function(<LvalueRefUnsafe<Const<p2_condition_variable_created_each_iteration_ConvertsToBool >>>::bind(& mut condition ), &raw mut __v);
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
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
#[constructor(value(i32))]
#[conversion_function(bool, const_lvalue_ref, explicit)]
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
            p2_continue_destroys_condition_variable_ConvertsToBool::conversion_function(<LvalueRefUnsafe<Const<p2_continue_destroys_condition_variable_ConvertsToBool >>>::bind(& mut condition ), &raw mut __v);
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
