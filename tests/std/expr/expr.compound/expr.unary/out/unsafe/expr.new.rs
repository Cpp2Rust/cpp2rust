#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut constructed_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut destroyed_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[constructor(constructor_2, i32)]
pub struct Counted {
    pub v: i32,
    pub w: i32,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(1);
        (&raw mut (*this).w).write(7);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut constructed_0)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (&raw mut (*this).w).write(7);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut constructed_0)).prefix_inc();
    }
}
impl Destructible for Counted {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Counted);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)).prefix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Pod {
    pub a: i32,
    pub b: i32,
}
pub unsafe fn test_2() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut constructed_0)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1))
    };
    let mut storage: *mut ::libc::c_void = c_malloc((::std::mem::size_of::<Counted>()));
    let mut p: *mut Counted = {
        let __p: *mut Counted = (storage).cast();
        Counted::constructor_2(__p, 5);
        __p
    };
    assert!(((p as *mut ::libc::c_void) == (storage)));
    assert!(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut constructed_0)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) == (0)))
    );
    assert!(((((*p).v) == (5)) && (((*p).w) == (7))));
    (*p).v = 6;
    assert!((((*(storage as *mut Counted)).v) == (6)));
    <Counted as Destructible>::destroy(LvalueRef::bind(&raw mut (*p)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) == (1)));
    let mut q: *mut Counted = {
        let __p: *mut Counted = (storage).cast();
        Counted::constructor_1(__p);
        __p
    };
    assert!(((q as *mut ::libc::c_void) == (storage)));
    assert!(
        ((((*q).v) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut constructed_0)) == (2)))
    );
    <Counted as Destructible>::destroy(LvalueRef::bind(&raw mut (*q)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) == (2)));
    c_free((storage));
}
pub unsafe fn test_3() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut constructed_0)) = {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) = 0;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1))
    };
    {
        object!(object, Counted::constructor_2(3));
        <Counted as Destructible>::destroy(LvalueRef::bind(&raw mut object));
        {
            let __p: *mut Counted = ((&mut object as *mut Counted) as *mut ::libc::c_void).cast();
            Counted::constructor_2(__p, 4);
            __p
        };
        assert!(((object.v) == (4)));
        assert!(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut constructed_0)) == (2))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) == (1)))
        );
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_1)) == (2)));
    let mut x: i32 = 1;
    let mut y: i32 = x;
    {
        let __p: *mut i32 = ((&mut x as *mut i32) as *mut ::libc::c_void).cast();
        (__p).write(2);
        __p
    };
    assert!((((y) == (1)) && ((x) == (2))));
}
pub unsafe fn test_4() {
    object!(object, Counted::constructor_2(3));
    let mut p: *mut Counted = {
        let __p: *mut Counted = ((&mut object as *mut Counted) as *mut ::libc::c_void).cast();
        Counted::constructor_2(__p, ((object.v) + (object.w)));
        __p
    };
    assert!(((((*p).v) == (10)) && (((*p).w) == (7))));
}
pub unsafe fn test_5() {
    let mut storage: *mut ::libc::c_void = c_malloc((::std::mem::size_of::<Pod>()));
    let mut i: *mut i32 = {
        let __p: *mut i32 = (storage).cast();
        __p
    };
    (*i) = 8;
    assert!(((*i) == (8)));
    i = {
        let __p: *mut i32 = (storage).cast();
        (__p).write(0_i32);
        __p
    };
    assert!(((*i) == (0)));
    let mut pod: *mut Pod = {
        let __p: *mut Pod = (storage).cast();
        (__p).write(Pod { a: 1, b: 2 });
        __p
    };
    assert!(((((*pod).a) == (1)) && (((*pod).b) == (2))));
    pod = {
        let __p: *mut Pod = (storage).cast();
        (__p).write(<Pod>::default());
        __p
    };
    assert!(((((*pod).a) == (0)) && (((*pod).b) == (0))));
    c_free((storage));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_2();
    test_3();
    test_4();
    test_5();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const constructed_0);
    std::cell::LazyCell::force(&*&raw const destroyed_1);
}
