#![feature(arbitrary_self_types, arbitrary_self_types_pointers)]
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut dtors_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut sum_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut calls_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Counter {
    pub x: i32,
}
impl Destructible for Counter {
    unsafe fn destroy(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut Counter);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtors_0)) += 1;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Reader {
    pub x: i32,
}
impl Destructible for Reader {
    unsafe fn destroy(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut Reader);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut sum_1)) += (*this).x;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Wrapper {
    pub inner: Reader,
}
pub unsafe fn get_null_3() -> *mut Reader {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_2)) += 1;
    return std::ptr::null_mut();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c1: *mut Counter = std::ptr::null_mut();
    {
        let __p = c1;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut c2: *mut Counter = std::ptr::null_mut();
    {
        let __p = c2;
        if !__p.is_null() {
            for __i in (0..libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                / ::std::mem::size_of::<Counter>())
                .rev()
            {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
            }
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<Counter>(),
            )))
        }
    };
    let mut r1: *mut Reader = std::ptr::null_mut();
    {
        let __p = r1;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut r2: *mut Reader = std::ptr::null_mut();
    {
        let __p = r2;
        if !__p.is_null() {
            for __i in (0..libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                / ::std::mem::size_of::<Reader>())
                .rev()
            {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
            }
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<Reader>(),
            )))
        }
    };
    let mut w1: *mut Wrapper = std::ptr::null_mut();
    {
        let __p = w1;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut w2: *mut Wrapper = std::ptr::null_mut();
    {
        let __p = w2;
        if !__p.is_null() {
            for __i in (0..libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                / ::std::mem::size_of::<Wrapper>())
                .rev()
            {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
            }
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<Wrapper>(),
            )))
        }
    };
    {
        let __p = get_null_3();
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    {
        let __p = get_null_3();
        if !__p.is_null() {
            for __i in (0..libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                / ::std::mem::size_of::<Reader>())
                .rev()
            {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.add(__i)));
            }
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<Reader>(),
            )))
        }
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtors_0)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut sum_1)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut calls_2)) == (2)));
    let mut live_c: *mut Counter = (Box::leak(Box::new(Counter { x: 1 })) as *mut Counter);
    {
        let __p = live_c;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut live_r: *mut Reader = (Box::leak(Box::new(Reader { x: 10 })) as *mut Reader);
    {
        let __p = live_r;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut live_w: *mut Wrapper = (Box::leak(Box::new(Wrapper {
        inner: Reader { x: 7 },
    })) as *mut Wrapper);
    {
        let __p = live_w;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut dtors_0)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut sum_1)) == (17)));
    libc::printf(
        c"dtors=%d sum=%d calls=%d\n".as_ptr() as *const libc::c_char,
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtors_0)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut sum_1)),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut calls_2)),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const dtors_0);
    std::cell::LazyCell::force(&*&raw const sum_1);
    std::cell::LazyCell::force(&*&raw const calls_2);
}
