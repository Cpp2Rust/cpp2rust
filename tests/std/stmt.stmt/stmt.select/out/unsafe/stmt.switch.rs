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
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
#[constructor(constructor_1)]
#[constructor(constructor_2, LvalueRefUnsafe<Const<LifetimeTracked >>)]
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
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRefUnsafe<Const<LifetimeTracked>>) {
        let _a0 = (_a0.as_ptr() as *const LifetimeTracked);
        (&raw mut (*this).uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_1)).prefix_inc();
    }
    pub unsafe fn use_(this: *const Self) {
        (*(&raw const (*this).uses).cast_mut()).prefix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_3)).prefix_inc();
    }
}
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
#[derive(ConversionsUnsafe)]
#[conversions(copy)]
#[conversion_function(to_i32, LvalueRefUnsafe<Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt >>, i32 )]
pub struct p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    pub value: i32,
}
impl p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (*this).value;
    }
}
impl DestructibleUnsafe for p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6)).prefix_inc();
    }
}
impl Cpp17EqualityComparableUnsafe
    for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
        __rhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
    ) {
        let __lhs = (__lhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        let __rhs = (__rhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        __return.write(
            ((unsafe {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const (*__lhs),
                )
            }) == (unsafe {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const (*__rhs),
                )
            })),
        );
    }
    unsafe fn is_equal(
        __lhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
        __rhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
    ) -> bool {
        let __lhs = (__lhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        let __rhs = (__rhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        return ((unsafe {
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                &raw const (*__lhs),
            )
        }) == (unsafe {
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                &raw const (*__rhs),
            )
        }));
    }
}
impl WeaklyEqualityComparableWithUnsafe
    for p2_condition_variable_lives_for_whole_statement_ConvertsToInt
{
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
        __rhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
    ) {
        let __lhs = (__lhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        let __rhs = (__rhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        __return.write(
            ((unsafe {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const (*__lhs),
                )
            }) != (unsafe {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const (*__rhs),
                )
            })),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
        __rhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
    ) -> bool {
        let __lhs = (__lhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        let __rhs = (__rhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        return ((unsafe {
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                &raw const (*__lhs),
            )
        }) != (unsafe {
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                &raw const (*__rhs),
            )
        }));
    }
}
impl LessThanComparableUnsafe for p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
        __rhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
    ) {
        let __lhs = (__lhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        let __rhs = (__rhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        __return.write(
            ((unsafe {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const (*__lhs),
                )
            }) < (unsafe {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const (*__rhs),
                )
            })),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
        __rhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
    ) -> bool {
        let __lhs = (__lhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        let __rhs = (__rhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        return ((unsafe {
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                &raw const (*__lhs),
            )
        }) < (unsafe {
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                &raw const (*__rhs),
            )
        }));
    }
}
impl PartiallyOrderedWithUnsafe for p2_condition_variable_lives_for_whole_statement_ConvertsToInt {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
        __rhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
    ) {
        let __lhs = (__lhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        let __rhs = (__rhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        __return.write(
            ((unsafe {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const (*__lhs),
                )
            }) < (unsafe {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const (*__rhs),
                )
            })),
        );
    }
    unsafe fn is_less(
        __lhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
        __rhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
    ) -> bool {
        let __lhs = (__lhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        let __rhs = (__rhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        return ((unsafe {
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                &raw const (*__lhs),
            )
        }) < (unsafe {
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                &raw const (*__rhs),
            )
        }));
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
        __rhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
    ) {
        let __lhs = (__lhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        let __rhs = (__rhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        __return.write(
            ((unsafe {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const (*__lhs),
                )
            }) > (unsafe {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const (*__rhs),
                )
            })),
        );
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
        __rhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
    ) -> bool {
        let __lhs = (__lhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        let __rhs = (__rhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        return ((unsafe {
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                &raw const (*__lhs),
            )
        }) > (unsafe {
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                &raw const (*__rhs),
            )
        }));
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
        __rhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
    ) {
        let __lhs = (__lhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        let __rhs = (__rhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        __return.write(
            ((unsafe {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const (*__lhs),
                )
            }) <= (unsafe {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const (*__rhs),
                )
            })),
        );
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
        __rhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
    ) -> bool {
        let __lhs = (__lhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        let __rhs = (__rhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        return ((unsafe {
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                &raw const (*__lhs),
            )
        }) <= (unsafe {
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                &raw const (*__rhs),
            )
        }));
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
        __rhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
    ) {
        let __lhs = (__lhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        let __rhs = (__rhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        __return.write(
            ((unsafe {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const (*__lhs),
                )
            }) >= (unsafe {
                p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                    &raw const (*__rhs),
                )
            })),
        );
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
        __rhs: LvalueRefUnsafe<
            Const<p2_condition_variable_lives_for_whole_statement_ConvertsToInt>,
        >,
    ) -> bool {
        let __lhs = (__lhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        let __rhs = (__rhs.as_ptr()
            as *const p2_condition_variable_lives_for_whole_statement_ConvertsToInt);
        return ((unsafe {
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                &raw const (*__lhs),
            )
        }) >= (unsafe {
            p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                &raw const (*__rhs),
            )
        }));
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
                (unsafe {
                    p2_condition_variable_lives_for_whole_statement_ConvertsToInt::to_i32(
                        &raw const selector,
                    )
                })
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
        object_unsafe!(guard, LifetimeTracked::constructor_1());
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
