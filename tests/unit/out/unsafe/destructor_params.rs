#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut destroyed_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut last_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, CopyConstructible, Movable,
)]
#[memberwise(copy_assign)]
pub struct S {
    pub v: i32,
}
impl Destructible for S {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)).postfix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) = (*this).v;
    }
}
pub unsafe fn by_value_2(s: ParameterObject<S>) -> i32 {
    let s = (s.as_ptr() as *mut S);
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (0)));
    return (*s).v;
}
pub unsafe fn with_default_3(s: ParameterObject<S>) -> i32 {
    let s = (s.as_ptr() as *mut S);
    return (*s).v;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, ParameterObject<S >)]
pub struct Holder {
    pub v: i32,
}
impl Holder {
    pub unsafe fn constructor_1(this: *mut Self, s: ParameterObject<S>) {
        let s = (s.as_ptr() as *mut S);
        (&raw mut (*this).v).write((*s).v);
    }
    pub unsafe fn add(this: *const Self, s: ParameterObject<S>) -> i32 {
        let s = (s.as_ptr() as *mut S);
        return (((*this).v) + ((*s).v));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut s: S = S { v: 1 };
        let _dtor_s =
            std::mem::DropGuard::new(&raw mut s, |__p| unsafe { Destructible::destroy(__p) });
        {
            let mut __tmp_0: S;
            assert!(
                (({
                    __tmp_0 = s.clone();
                    by_value_2(ParameterObject::bind(&mut __tmp_0))
                }) == (1))
            )
        };
        assert!(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (1))
        );
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (2)));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    {
        let mut __tmp_1: S;
        assert!(
            (({
                __tmp_1 = S { v: 2 };
                by_value_2(ParameterObject::bind(&mut __tmp_1))
            }) == (2))
        )
    };
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (2))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    {
        let mut __tmp_2: S;
        assert!(
            (({
                __tmp_2 = S { v: 5 };
                with_default_3(ParameterObject::bind(&mut __tmp_2))
            }) == (5))
        )
    };
    assert!(
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1))
            && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (5))
    );
    (*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) = 0;
    {
        object!(h, Holder, |h| {
            let mut __tmp_3: S;
            Holder::constructor_1(
                h,
                ParameterObject::bind({
                    __tmp_3 = S { v: 3 };
                    &mut __tmp_3
                }),
            )
        });
        assert!(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (1))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (3))
        );
        {
            let mut __tmp_4: S;
            assert!(
                (({
                    __tmp_4 = S { v: 4 };
                    Holder::add(&raw const h, ParameterObject::bind(&mut __tmp_4))
                }) == (7))
            )
        };
        assert!(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (2))
                && ((*std::cell::LazyCell::force_mut(&mut *&raw mut last_1)) == (4))
        );
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut destroyed_0)) == (2)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const destroyed_0);
    std::cell::LazyCell::force(&*&raw const last_1);
}
