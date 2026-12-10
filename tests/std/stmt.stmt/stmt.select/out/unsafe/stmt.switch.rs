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
pub static mut matching_case_runs_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: i32 = 0_i32;
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut matching_case_runs_4,
                ))
            });
            __static
        }
    });
pub static mut other_case_runs_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut other_case_runs_5,
            ))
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6)).prefix_inc();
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
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: i32 = 0_i32;
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut matching_case_runs_8,
                ))
            });
            __static
        }
    });
pub static mut other_case_runs_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 0_i32;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(
                &mut *&raw mut other_case_runs_9,
            ))
        });
        __static
    }
});
pub unsafe fn test_10() {
    LifetimeTracked::reset();
    let mut selector: i32 = 9;
    {
        object!(guard, LifetimeTracked::constructor_1());
        let mut selector: i32 = 2;
        'switch: {
            match { selector } {
                __v if __v == 2 => {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut matching_case_runs_8))
                        .prefix_inc();
                    LifetimeTracked::use_(&raw const guard);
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
