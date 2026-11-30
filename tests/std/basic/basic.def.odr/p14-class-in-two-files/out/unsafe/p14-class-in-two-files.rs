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
    DestructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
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
    pub unsafe fn destructor(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)).prefix_inc();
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
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct AssertsDtorCountAtExit {
    pub expected: i32,
}
impl AssertsDtorCountAtExit {
    pub unsafe fn destructor(&mut self) {
        assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_2)) == (self.expected)));
    }
}
pub static mut check_4: std::cell::LazyCell<AssertsDtorCountAtExit> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = AssertsDtorCountAtExit { expected: 2 };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(&raw mut *std::cell::LazyCell::force_mut(
                    &mut *&raw mut check_4,
                ))
            });
            __static
        }
    });
pub static mut shared_5: std::cell::LazyCell<LifetimeTracked> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
                LifetimeTracked::construct(&mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(&raw mut *std::cell::LazyCell::force_mut(
                    &mut *&raw mut shared_5,
                ))
            });
            __static
        }
    });
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    CopyAssignableUnsafe,
    MoveAssignableUnsafe,
    Default,
)]
pub struct HasInlineMembers {}
impl HasInlineMembers {
    pub unsafe fn instance() -> *mut LifetimeTracked {
        return &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut local_6));
    }
}
static mut local_6: std::cell::LazyCell<LifetimeTracked> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
            LifetimeTracked::construct(&mut __v);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(&raw mut *std::cell::LazyCell::force_mut(
                &mut *&raw mut local_6,
            ))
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
    (unsafe { LifetimeTracked::use_(&(*std::cell::LazyCell::force_mut(&mut *&raw mut shared_5))) });
    (unsafe { LifetimeTracked::use_(&(*(unsafe { HasInlineMembers::instance() }))) });
    (unsafe { b_use_7() });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (2)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut shared_5)).uses) == (2)));
    assert!((((*(unsafe { HasInlineMembers::instance() })).uses) == (2)));
    assert!(
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut shared_5))
            as *mut LifetimeTracked)
            == (unsafe { b_shared_address_8() }))
    );
    assert!(((unsafe { HasInlineMembers::instance() }) == (unsafe { b_instance_address_9() })));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_1)) == (0)));
    return 0;
}
pub unsafe fn b_use_7() {
    (unsafe { LifetimeTracked::use_(&(*std::cell::LazyCell::force_mut(&mut *&raw mut shared_5))) });
    (unsafe { LifetimeTracked::use_(&(*(unsafe { HasInlineMembers::instance() }))) });
}
pub unsafe fn b_shared_address_8() -> *mut LifetimeTracked {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut shared_5))
        as *mut LifetimeTracked);
}
pub unsafe fn b_instance_address_9() -> *mut LifetimeTracked {
    return (unsafe { HasInlineMembers::instance() });
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ctorCount_0);
    std::cell::LazyCell::force(&*&raw const copyCount_1);
    std::cell::LazyCell::force(&*&raw const dtorCount_2);
    std::cell::LazyCell::force(&*&raw const useCount_3);
    std::cell::LazyCell::force(&*&raw const check_4);
    std::cell::LazyCell::force(&*&raw const shared_5);
}
