#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
static mut inner_const_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 1;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut inner_const_0))
        });
        __static
    }
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct C {}
impl C {
    pub unsafe fn get(this: *mut Self) -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut inner_const_0));
    }
}
pub static mut inner_const_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 2;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut inner_const_1))
        });
        __static
    }
});
pub type anon_3 = u32;
pub const anon_3_kValue: anon_3 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {}
impl S {
    pub unsafe fn f() -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2));
    }
}
pub static mut counter_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: i32 = 10;
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut counter_2))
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
    let mut c: C = <C>::default();
    assert!(((C::get(&raw mut c,)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut inner_const_1)) == (2)));
    let mut s: S = <S>::default();
    let mut p: *mut S = (&mut s as *mut S);
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut inner_const_1)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut inner_const_1)) == (2)));
    assert!(((anon_3_kValue as i32) == (3)));
    assert!(((anon_3_kValue as i32) == (3)));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)) = 20;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)) == (20)));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)) += 5;
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)) == (25)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut counter_2)) == (25)));
    assert!(((S::f()) == (25)));
    assert!(((S::f()) == (25)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const inner_const_0);
    std::cell::LazyCell::force(&*&raw const inner_const_1);
    std::cell::LazyCell::force(&*&raw const counter_2);
}
