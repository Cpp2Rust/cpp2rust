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
pub static mut matching_case_runs_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut other_case_runs_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut dtorCount_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
#[derive(Conversions)]
#[conversions(copy)]
#[conversion_function(to_i32, LvalueRef<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt >>, i32 )]
pub struct p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    pub value: i32,
}
impl p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*this).value;
    }
}
impl Destructible for p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    unsafe fn destroy(this: *mut Self) {
        PrefixIncrement::prefix_increment(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6))).bind_lvalue(),
        );
    }
}
operators!(
    p2_condition_variable_lives_for_whole_statement_ConvertsToInt,
    is_equal = |__lhs, __rhs| {
        ((p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
            &raw const (*__lhs),
        )) == (p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
            &raw const (*__rhs),
        )))
    },
    is_not_equal = |__lhs, __rhs| {
        ((p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
            &raw const (*__lhs),
        )) != (p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
            &raw const (*__rhs),
        )))
    },
    is_less = |__lhs, __rhs| {
        ((p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
            &raw const (*__lhs),
        )) < (p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
            &raw const (*__rhs),
        )))
    },
    is_greater = |__lhs, __rhs| {
        ((p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
            &raw const (*__lhs),
        )) > (p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
            &raw const (*__rhs),
        )))
    },
    is_less_equal = |__lhs, __rhs| {
        ((p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
            &raw const (*__lhs),
        )) <= (p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
            &raw const (*__rhs),
        )))
    },
    is_greater_equal = |__lhs, __rhs| {
        ((p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
            &raw const (*__lhs),
        )) >= (p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
            &raw const (*__rhs),
        )))
    },
);
pub unsafe fn test_7() {
    {
        let mut selector: p2_condition_variable_lives_for_whole_statement_ConvertsToInt =
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt { value: 2 };
        let _dtor_selector = std::mem::DropGuard::new(&raw mut selector, |__p| unsafe {
            Destructible::destroy(__p)
        });
        'switch: {
            match {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const selector,
                )
            } {
                __v if __v == 2 => {
                    PrefixIncrement::prefix_increment(
                        (&mut (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut matching_case_runs_4,
                        )))
                            .bind_lvalue(),
                    );
                    assert!(((selector.value) == (2)));
                    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6)) == (0)));
                    break 'switch;
                }
                _ => {
                    PrefixIncrement::prefix_increment(
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut other_case_runs_5)))
                            .bind_lvalue(),
                    );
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
    LifetimeTracked::reset();
    let mut selector: i32 = 9;
    {
        object!(guard, LifetimeTracked::constructor_1());
        let mut selector: i32 = 2;
        'switch: {
            match { selector } {
                __v if __v == 2 => {
                    PrefixIncrement::prefix_increment(
                        (&mut (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut matching_case_runs_8,
                        )))
                            .bind_lvalue(),
                    );
                    LifetimeTracked::use_(&raw const guard);
                    assert!(((guard.uses) == (1)));
                    assert!(((selector) == (2)));
                    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (0)));
                    break 'switch;
                }
                _ => {
                    PrefixIncrement::prefix_increment(
                        (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut other_case_runs_9)))
                            .bind_lvalue(),
                    );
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
    'loop_: while (({
        let mut __v: i32 = ZeroInitialization::zero_init();
        PostfixDecrement::postfix_decrement(&raw mut __v, (&mut x).bind_lvalue());
        __v
    }) > (0))
    {
        std::hint::cold_path();
        {
            r += 10;
        };
    }
    return r;
}
pub unsafe fn test_12() {
    assert!(((classify_11(1,)) == (-1_i32)));
    assert!(((classify_11(2,)) == (22)));
    assert!(((classify_11(3,)) == (33)));
    assert!(((classify_11(0,)) == (0)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_12();
    test_7();
    test_10();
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
