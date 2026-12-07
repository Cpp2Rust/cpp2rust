#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut ctorCount_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copyCount_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut dtorCount_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut useCount_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(CppRecord, Memberwise, MoveConstructible, MoveAssignable, Swappable)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRef<Const<LifetimeTracked >>)]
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
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).uses).write(0);
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0))).bind_lvalue(),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<LifetimeTracked>>) {
        let _a0 = (_a0.as_ptr() as *const LifetimeTracked);
        (&raw mut (*this).uses).write(0);
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_1))).bind_lvalue(),
        );
    }
    pub unsafe fn use_(this: *const Self) {
        PrefixIncrement::prefix_increment(((&raw const (*this).uses).cast_mut()).bind_lvalue());
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_3))).bind_lvalue(),
        );
    }
}
impl Destructible for LifetimeTracked {
    unsafe fn destroy(this: *mut Self) {
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2))).bind_lvalue(),
        );
    }
}
pub static mut then_runs_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut else_runs_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut dtorCount_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[conversion_function(to_bool, LvalueRef<Const<p1_1_condition_variable_visible_in_else_ConvertsToBool >>, bool , explicit)]
pub struct p1_1_condition_variable_visible_in_else_ConvertsToBool {
    pub value: i32,
}
impl p1_1_condition_variable_visible_in_else_ConvertsToBool {
    pub unsafe fn to_bool(this: *const Self) -> bool {
        return (((*this).value) != (0));
    }
}
impl Destructible for p1_1_condition_variable_visible_in_else_ConvertsToBool {
    unsafe fn destroy(this: *mut Self) {
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6))).bind_lvalue(),
        );
    }
}
pub unsafe fn test_7() {
    {
        let mut condition: p1_1_condition_variable_visible_in_else_ConvertsToBool =
            p1_1_condition_variable_visible_in_else_ConvertsToBool { value: 0 };
        let _dtor_condition = std::mem::DropGuard::new(&raw mut condition, |__p| unsafe {
            Destructible::destroy(__p)
        });
        if p1_1_condition_variable_visible_in_else_ConvertsToBool::to_bool(&raw const condition) {
            PrefixIncrement::prefix_increment(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut then_runs_4))).bind_lvalue(),
            );
        } else {
            PrefixIncrement::prefix_increment(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_5))).bind_lvalue(),
            );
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
            Destructible::destroy(__p)
        });
        if p1_1_condition_variable_visible_in_else_ConvertsToBool::to_bool(&raw const condition) {
            PrefixIncrement::prefix_increment(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut then_runs_4))).bind_lvalue(),
            );
            assert!(((condition.value) == (6)));
            assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6)) == (1)));
        } else {
            PrefixIncrement::prefix_increment(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_5))).bind_lvalue(),
            );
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
                PrefixIncrement::prefix_increment((&mut iterations).bind_lvalue());
                sum += index;
            }
            PrefixIncrement::prefix_increment((&mut index).bind_lvalue());
        }
    }
    assert!(((iterations) == (3)));
    assert!(((sum) == (3)));
    assert!(((index) == (42)));
}
pub unsafe fn test_9() {
    LifetimeTracked::reset();
    object!(scoped, LifetimeTracked::constructor_1());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (1)));
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (3)) {
            'for_body: {
                object!(scoped, LifetimeTracked::constructor_1());
            }
            PrefixIncrement::prefix_increment((&mut index).bind_lvalue());
        }
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (4)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (3)));
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (4)) {
        object!(scoped, LifetimeTracked::constructor_1());
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (4)));
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (0)) {
    } else {
        object!(scoped, LifetimeTracked::constructor_1());
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (6)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (5)));
    LifetimeTracked::use_(&raw const scoped);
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
    LifetimeTracked::reset();
    object!(tracked, LifetimeTracked::constructor_1());
    {
        object!(tracked, LifetimeTracked::constructor_1());
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (2)));
        LifetimeTracked::use_(&raw const tracked);
        assert!(((tracked.uses) == (1)));
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (0)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (1)));
    assert!(((tracked.uses) == (0)));
    LifetimeTracked::use_(&raw const tracked);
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
                            PrefixIncrement::prefix_increment(
                                (&mut inner_iterations).bind_lvalue(),
                            );
                            sum += index;
                        }
                        PrefixIncrement::prefix_increment((&mut index).bind_lvalue());
                    }
                }
            }
            {
                PrefixIncrement::prefix_increment((&mut index).bind_lvalue());
                PrefixIncrement::prefix_increment((&mut outer_iterations).bind_lvalue())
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
                    PrefixIncrement::prefix_increment(
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut inner_then_runs_13)))
                            .bind_lvalue(),
                    );
                } else {
                    PrefixIncrement::prefix_increment(
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut inner_else_runs_14)))
                            .bind_lvalue(),
                    );
                    assert!(((choice) == (0)));
                }
            }
        } else {
            PrefixIncrement::prefix_increment(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut outer_else_runs_15)))
                    .bind_lvalue(),
            );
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
    test_7();
    test_8();
    test_9();
    test_10();
    test_11();
    test_12();
    test_16();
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
