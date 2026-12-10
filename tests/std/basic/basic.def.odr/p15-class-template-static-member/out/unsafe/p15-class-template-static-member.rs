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
pub static mut member_4: std::cell::LazyCell<LifetimeTracked> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: LifetimeTracked = {
                let mut __v: LifetimeTracked = ZeroInitialization::zero_init();
                LifetimeTracked::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut member_4))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct HasStaticMember_int_ {}
pub static mut member_5: std::cell::LazyCell<LifetimeTracked> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: LifetimeTracked = {
                let mut __v: LifetimeTracked = ZeroInitialization::zero_init();
                LifetimeTracked::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut member_5))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct HasStaticMember_long_ {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    LifetimeTracked::use_(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut member_4)));
    b_use_int_6();
    b_use_long_7();
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut member_4)).uses) == (2)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut member_5)).uses) == (1)));
    assert!(
        ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut member_4))
            as *mut LifetimeTracked)
            == (b_int_address_8()))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_0)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_1)) == (0)));
    return 0;
}
pub unsafe fn b_use_int_6() {
    LifetimeTracked::use_(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut member_4)));
}
pub unsafe fn b_use_long_7() {
    LifetimeTracked::use_(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut member_5)));
}
pub unsafe fn b_int_address_8() -> *mut LifetimeTracked {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut member_4))
        as *mut LifetimeTracked);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ctorCount_0);
    std::cell::LazyCell::force(&*&raw const copyCount_1);
    std::cell::LazyCell::force(&*&raw const dtorCount_2);
    std::cell::LazyCell::force(&*&raw const useCount_3);
    std::cell::LazyCell::force(&*&raw const member_4);
    std::cell::LazyCell::force(&*&raw const member_5);
}
