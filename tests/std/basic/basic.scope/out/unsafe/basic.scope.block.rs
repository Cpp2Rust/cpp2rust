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
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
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
    pub unsafe fn construct(&mut self) {
        (&raw mut self.uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)).prefix_inc();
    }
    pub unsafe fn use_(&self) {
        (*(&raw const self.uses).cast_mut()).prefix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_3)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for LifetimeTracked {
    unsafe fn copy_constructor(&mut self, _a0: *const LifetimeTracked) {
        (&raw mut self.uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_1)).prefix_inc();
    }
}
impl DestructibleUnsafe for LifetimeTracked {
    unsafe fn destroy(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for LifetimeTracked {
    unsafe fn copy_assign(&mut self, _a0: *const LifetimeTracked) -> *mut LifetimeTracked {
        self.uses = (*_a0).uses;
        return &mut (*(self as *mut LifetimeTracked));
    }
}
impl Clone for LifetimeTracked {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const LifetimeTracked);
            __v
        }
    }
}
impl Default for LifetimeTracked {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
                LifetimeTracked::construct(&mut __v);
                __v
            }
        }
    }
}
pub static mut then_runs_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut else_runs_5: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut dtorCount_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe, Default)]
pub struct p1_1_condition_variable_visible_in_else_ConvertsToBool {
    pub value: i32,
}
impl p1_1_condition_variable_visible_in_else_ConvertsToBool {
    pub unsafe fn to_bool(&self) -> bool {
        return ((self.value) != (0));
    }
}
impl DestructibleUnsafe for p1_1_condition_variable_visible_in_else_ConvertsToBool {
    unsafe fn destroy(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_6)).prefix_inc();
    }
}
pub unsafe fn test_7() {
    {
        let mut condition: p1_1_condition_variable_visible_in_else_ConvertsToBool =
            p1_1_condition_variable_visible_in_else_ConvertsToBool { value: 0 };
        let _dtor_condition = std::mem::DropGuard::new(&raw mut condition, |__p| unsafe {
            DestructibleUnsafe::destroy(&mut *__p)
        });
        if (unsafe { p1_1_condition_variable_visible_in_else_ConvertsToBool::to_bool(&condition) })
        {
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
            DestructibleUnsafe::destroy(&mut *__p)
        });
        if (unsafe { p1_1_condition_variable_visible_in_else_ConvertsToBool::to_bool(&condition) })
        {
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
    let mut scoped: LifetimeTracked = {
        let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
        LifetimeTracked::construct(&mut __v);
        __v
    };
    let _dtor_scoped = std::mem::DropGuard::new(&raw mut scoped, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (1)));
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (3)) {
            'for_body: {
                let mut scoped: LifetimeTracked = {
                    let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
                    LifetimeTracked::construct(&mut __v);
                    __v
                };
                let _dtor_scoped = std::mem::DropGuard::new(&raw mut scoped, |__p| unsafe {
                    DestructibleUnsafe::destroy(&mut *__p)
                });
            }
            index.prefix_inc();
        }
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (4)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (3)));
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (4)) {
        let mut scoped: LifetimeTracked = {
            let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
            LifetimeTracked::construct(&mut __v);
            __v
        };
        let _dtor_scoped = std::mem::DropGuard::new(&raw mut scoped, |__p| unsafe {
            DestructibleUnsafe::destroy(&mut *__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (4)));
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (0)) {
    } else {
        let mut scoped: LifetimeTracked = {
            let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
            LifetimeTracked::construct(&mut __v);
            __v
        };
        let _dtor_scoped = std::mem::DropGuard::new(&raw mut scoped, |__p| unsafe {
            DestructibleUnsafe::destroy(&mut *__p)
        });
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (6)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (5)));
    (unsafe { LifetimeTracked::use_(&scoped) });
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
    let mut tracked: LifetimeTracked = {
        let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
        LifetimeTracked::construct(&mut __v);
        __v
    };
    let _dtor_tracked = std::mem::DropGuard::new(&raw mut tracked, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    {
        let mut tracked: LifetimeTracked = {
            let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
            LifetimeTracked::construct(&mut __v);
            __v
        };
        let _dtor_tracked = std::mem::DropGuard::new(&raw mut tracked, |__p| unsafe {
            DestructibleUnsafe::destroy(&mut *__p)
        });
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (2)));
        (unsafe { LifetimeTracked::use_(&tracked) });
        assert!(((tracked.uses) == (1)));
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (0)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (1)));
    assert!(((tracked.uses) == (0)));
    (unsafe { LifetimeTracked::use_(&tracked) });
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
