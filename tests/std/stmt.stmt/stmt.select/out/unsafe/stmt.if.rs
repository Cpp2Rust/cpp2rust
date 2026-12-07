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
pub unsafe fn test_6() {
    LifetimeTracked::reset();
    let mut choice: i32 = 9;
    {
        object!(guard, LifetimeTracked::constructor_1());
        let mut choice: i32 = 0;
        if (choice != 0) {
            PrefixIncrement::prefix_increment(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut then_runs_4))).bind_lvalue(),
            );
        } else {
            PrefixIncrement::prefix_increment(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_5))).bind_lvalue(),
            );
            LifetimeTracked::use_(&raw const guard);
            assert!(((guard.uses) == (1)));
            assert!(((choice) == (0)));
            assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (0)));
        }
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut then_runs_4)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_5)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (1)));
    {
        object!(guard, LifetimeTracked::constructor_1());
        let mut choice: i32 = 4;
        if (choice != 0) {
            PrefixIncrement::prefix_increment(
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut then_runs_4))).bind_lvalue(),
            );
            LifetimeTracked::use_(&raw const guard);
            assert!(((guard.uses) == (1)));
            assert!(((choice) == (4)));
            assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (1)));
        }
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut then_runs_4)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (2)));
    assert!(((choice) == (9)));
}
pub unsafe fn pick_7() -> i32 {
    {
        return 2;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn only_then_8() -> i32 {
    let mut r: i32 = 3;
    {}
    return r;
}
pub unsafe fn test_9() {
    assert!(((pick_7()) == (2)));
    assert!(((only_then_8()) == (3)));
}
pub unsafe fn pick_10() -> i32 {
    {
        return 2;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn only_then_11() -> i32 {
    let mut r: i32 = 3;
    {
        r = 4;
    }
    return r;
}
pub unsafe fn test_12() {
    assert!(((pick_10()) == (2)));
    assert!(((only_then_11()) == (4)));
}
pub unsafe fn classify_13(mut x: i32) -> i32 {
    let mut r: i32 = 0;
    if ((x) > (0)) {
        r = 1;
    } else {
        std::hint::cold_path();
    }
    if ((x) < (-10_i32)) {
        std::hint::cold_path();
        r += 2;
    } else {
        r += 3;
    }
    if ((x) == (5)) {
        std::hint::cold_path();
        r += 4;
    } else {
        r += 5;
    }
    if ((x) == (7)) {
        r = 7;
    } else {
        std::hint::cold_path();
        if ((x) == (8)) {
            r = 8;
        }
    }
    return r;
}
pub unsafe fn test_14() {
    assert!(((classify_13(1,)) == (9)));
    assert!(((classify_13(5,)) == (8)));
    assert!(((classify_13(-20_i32,)) == (7)));
    assert!(((classify_13(7,)) == (7)));
    assert!(((classify_13(8,)) == (8)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_14();
    test_6();
    test_9();
    test_12();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ctorCount_0);
    std::cell::LazyCell::force(&*&raw const copyCount_1);
    std::cell::LazyCell::force(&*&raw const dtorCount_2);
    std::cell::LazyCell::force(&*&raw const useCount_3);
    std::cell::LazyCell::force(&*&raw const then_runs_4);
    std::cell::LazyCell::force(&*&raw const else_runs_5);
}
