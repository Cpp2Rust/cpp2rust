#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut ctorCount_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0))
        });
        __static
    }
});
pub static mut dtorCount_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_1))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct p2_condition_variable_created_each_iteration_ConvertsToBool {
    pub value: i32,
}
impl p2_condition_variable_created_each_iteration_ConvertsToBool {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)).prefix_inc();
    }
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return (((*this).value) != (0));
    }
}
impl Destructible for p2_condition_variable_created_each_iteration_ConvertsToBool {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_1)).prefix_inc();
    }
}
pub unsafe fn test_2() {
    let mut remaining: i32 = 2;
    let mut iterations: i32 = 0;
    'loop_: loop {
        object!(
            condition,
            p2_condition_variable_created_each_iteration_ConvertsToBool::constructor_1(remaining)
        );
        if !(p2_condition_variable_created_each_iteration_ConvertsToBool::to_bool(
            &raw const condition,
        )) {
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
pub static mut ctorCount_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_3))
        });
        __static
    }
});
pub static mut dtorCount_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_4))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct p2_continue_destroys_condition_variable_ConvertsToBool {
    pub value: i32,
}
impl p2_continue_destroys_condition_variable_ConvertsToBool {
    pub unsafe fn constructor_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).value).write(value);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_3)).prefix_inc();
    }
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return (((*this).value) != (0));
    }
}
impl Destructible for p2_continue_destroys_condition_variable_ConvertsToBool {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_4)).prefix_inc();
    }
}
pub unsafe fn test_5() {
    let mut remaining: i32 = 3;
    let mut continued: i32 = 0;
    let mut completed: i32 = 0;
    'loop_: loop {
        object!(
            condition,
            p2_continue_destroys_condition_variable_ConvertsToBool::constructor_1(remaining)
        );
        if !(p2_continue_destroys_condition_variable_ConvertsToBool::to_bool(&raw const condition))
        {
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
    test_2();
    test_5();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ctorCount_0);
    std::cell::LazyCell::force(&*&raw const dtorCount_1);
    std::cell::LazyCell::force(&*&raw const ctorCount_3);
    std::cell::LazyCell::force(&*&raw const dtorCount_4);
}
