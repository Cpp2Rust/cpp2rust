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
pub struct AssertsDtorCountAtExit {
    pub expected: i32,
}
impl DestructibleUnsafe for AssertsDtorCountAtExit {
    unsafe fn destroy(this: *mut Self) {
        assert!(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == ((*this).expected))
        );
    }
}
pub unsafe fn count_4() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut n_6)).prefix_inc());
}
pub unsafe fn count_7() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut n_9)).prefix_inc());
}
pub unsafe fn count_10() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut n_12)).prefix_inc());
}
static mut t_5: std::cell::LazyCell<LifetimeTracked> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
            <LifetimeTracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut t_5))
        });
        __static
    }
});
static mut n_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut t_8: std::cell::LazyCell<LifetimeTracked> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
            <LifetimeTracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut t_8))
        });
        __static
    }
});
static mut n_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
static mut t_11: std::cell::LazyCell<LifetimeTracked> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
            <LifetimeTracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut t_11))
        });
        __static
    }
});
static mut n_12: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut check_13: std::cell::LazyCell<AssertsDtorCountAtExit> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = AssertsDtorCountAtExit { expected: 4 };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut check_13))
            });
            __static
        }
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (0)));
    assert!(((unsafe { count_4() }) == (1)));
    assert!(((unsafe { b_count_local_15() }) == (1)));
    assert!(((unsafe { count_4() }) == (2)));
    assert!(((unsafe { count_7() }) == (1)));
    assert!(((unsafe { b_count_int_16() }) == (2)));
    assert!(((unsafe { count_7() }) == (3)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (3)));
    assert!(((unsafe { count_10() }) == (1)));
    assert!(((unsafe { b_count_long_17() }) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (4)));
    return 0;
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct S_14 {}
pub unsafe fn count_18() -> i32 {
    return (*(*std::cell::LazyCell::force_mut(&mut *&raw mut n_20)).prefix_inc());
}
static mut t_19: std::cell::LazyCell<LifetimeTracked> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
            <LifetimeTracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut t_19))
        });
        __static
    }
});
static mut n_20: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn b_count_int_16() -> i32 {
    return (unsafe { count_7() });
}
pub unsafe fn b_count_long_17() -> i32 {
    return (unsafe { count_10() });
}
pub unsafe fn b_count_local_15() -> i32 {
    return (unsafe { count_18() });
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct S_21 {}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ctorCount_0);
    std::cell::LazyCell::force(&*&raw const copyCount_1);
    std::cell::LazyCell::force(&*&raw const dtorCount_2);
    std::cell::LazyCell::force(&*&raw const useCount_3);
    std::cell::LazyCell::force(&*&raw const check_13);
}
