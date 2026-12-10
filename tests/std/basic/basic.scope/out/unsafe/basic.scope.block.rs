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
pub static mut copyCount_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_1))
        });
        __static
    }
});
pub static mut dtorCount_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2))
        });
        __static
    }
});
pub static mut useCount_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut useCount_3))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveConstructible, MoveAssignable, Swappable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<LifetimeTracked>>) {
        let _a0 = (_a0.as_ptr() as *const LifetimeTracked);
        (&raw mut (*this).uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_1)).prefix_inc();
    }
    pub unsafe fn use_(this: *const Self) {
        (*(&raw const (*this).uses).cast_mut()).prefix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_3)).prefix_inc();
    }
}
impl Destructible for LifetimeTracked {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)).prefix_inc();
    }
}
pub static mut then_runs_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut then_runs_4))
        });
        __static
    }
});
pub static mut else_runs_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_5))
        });
        __static
    }
});
pub static mut dtorCount_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6)).prefix_inc();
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
            Destructible::destroy(__p)
        });
        if p1_1_condition_variable_visible_in_else_ConvertsToBool::to_bool(&raw const condition) {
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
    LifetimeTracked::reset();
    object!(scoped, LifetimeTracked::constructor_1());
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (1)));
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (3)) {
            'for_body: {
                object!(scoped, LifetimeTracked::constructor_1());
            }
            index.prefix_inc();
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
pub static mut inner_then_runs_13: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut inner_then_runs_13,
            ))
        });
        __static
    }
});
pub static mut inner_else_runs_14: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut inner_else_runs_14,
            ))
        });
        __static
    }
});
pub static mut outer_else_runs_15: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut outer_else_runs_15,
            ))
        });
        __static
    }
});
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
