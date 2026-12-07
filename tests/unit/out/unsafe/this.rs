#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, i32 , Pointer<S >)]
#[constructor(constructor_3, i32 , Pointer<Const<S >>)]
pub struct S {
    pub a_: i32,
    pub self__: *mut S,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).self__).write(std::ptr::null_mut());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut a: i32, other: Pointer<S>) {
        let mut other = (other.as_ptr() as *mut S);
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).self__).write(std::ptr::null_mut());
        if ((this) == (other)) {
            (*this).self__ = std::ptr::null_mut();
        } else {
            (*this).self__ = other;
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, mut a: i32, other: Pointer<Const<S>>) {
        let mut other = (other.as_ptr() as *const S);
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).self__).write(std::ptr::null_mut());
        if (((this).cast_const()) == (other)) {
            (*this).self__ = std::ptr::null_mut();
        }
    }
    pub unsafe fn returns_this_reference(this: *mut Self) -> *mut S {
        return &mut (*this);
    }
    pub unsafe fn returns_this_pointer(this: *mut Self) -> *mut S {
        return this;
    }
    pub unsafe fn inc(this: *mut Self) -> *mut S {
        PrefixIncrement::prefix_increment((&mut (*this).a_).bind_lvalue());
        return &mut (*this);
    }
    pub unsafe fn set_from_this(this: *mut Self) {
        (*this).a_ = (((*this).a_) + (1));
    }
    pub unsafe fn get(this: *mut Self) -> i32 {
        return (*this).a_;
    }
    pub unsafe fn twice(this: *mut Self) -> i32 {
        return ((S::get(this)) * (2));
    }
    pub unsafe fn link(this: *mut Self) {
        (*this).self__ = this;
    }
    pub unsafe fn bump_me(this: *mut Self) {
        bump_0(this);
    }
    pub unsafe fn cref(this: *const Self) -> *const S {
        return &(*this);
    }
    pub unsafe fn is(this: *const Self, mut o: *const S) -> bool {
        return ((o) == (this));
    }
    pub unsafe fn destroy(this: *mut Self) {
        {
            let __p = this;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn reset(this: *mut Self) {
        (*this) = {
            let mut __v: S = ZeroInitialization::zero_init();
            S::constructor_1(&raw mut __v, 0);
            __v
        };
    }
    pub unsafe fn copy_if_different_const(this: *mut Self, mut other: *const S) -> bool {
        if (((this).cast_const()) == (other)) {
            return false;
        }
        (*this).a_ = (*other).a_;
        (*this).self__ = (*other).self__;
        return true;
    }
    pub unsafe fn copy_if_different(this: *mut Self, mut other: *mut S) -> bool {
        if ((this) == (other)) {
            return false;
        }
        (*this).a_ = (*other).a_;
        (*this).self__ = (*other).self__;
        return true;
    }
}
pub unsafe fn bump_0(mut p: *mut S) {
    PrefixIncrement::prefix_increment((&mut (*p).a_).bind_lvalue());
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1, i32)]
pub struct D {
    pub a_: i32,
}
impl D {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32) {
        (&raw mut (*this).a_).write(a);
        (*this).a_ *= 2;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, S::constructor_1(1));
    let ref_: *mut S = S::returns_this_reference(&raw mut s);
    PrefixIncrement::prefix_increment((&mut (*ref_).a_).bind_lvalue());
    assert!(((s.a_) == (2)));
    let mut ptr: *mut S = S::returns_this_pointer(&raw mut s);
    PrefixIncrement::prefix_increment((&mut (*ptr).a_).bind_lvalue());
    assert!(((s.a_) == (3)));
    S::inc(&raw mut (*S::inc(&raw mut (*S::inc(&raw mut s)))));
    assert!(((s.a_) == (6)));
    S::set_from_this(&raw mut s);
    assert!(((s.a_) == (7)));
    assert!(((S::twice(&raw mut s,)) == (14)));
    S::link(&raw mut s);
    assert!(((s.self__) == (&mut s as *mut S)));
    PrefixIncrement::prefix_increment((&mut (*s.self__).a_).bind_lvalue());
    assert!(((s.a_) == (8)));
    S::bump_me(&raw mut s);
    assert!(((s.a_) == (9)));
    object!(d, D::constructor_1(3));
    assert!(((d.a_) == (6)));
    let cr: *const S = S::cref(&raw const s);
    assert!((((*cr).a_) == (9)));
    object!(t, S::constructor_1(0));
    assert!(
        ({
            let _o: *const S = (&mut s as *mut S).cast_const();
            S::is(&raw const s, _o)
        })
    );
    assert!(!(S::is(&raw const s, (&mut t as *mut S).cast_const(),)));
    let mut p: *mut S = {
        let __p: *mut S = Box::leak(Box::new(<S>::zero_init()));
        S::constructor_1(__p, 1);
        __p
    };
    let mut q: *mut S = S::returns_this_pointer(&raw mut (*p));
    PrefixIncrement::prefix_increment((&mut (*q).a_).bind_lvalue());
    assert!((((*p).a_) == (2)));
    {
        let __p = p;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut h: *mut S = {
        let __p: *mut S = Box::leak(Box::new(<S>::zero_init()));
        S::constructor_1(__p, 5);
        __p
    };
    S::destroy(&raw mut (*h));
    S::reset(&raw mut s);
    assert!(((s.a_) == (0)));
    assert!((s.self__).is_null());
    assert!(
        ((({
            let _other: *mut S = (&mut s as *mut S);
            S::copy_if_different(&raw mut s, _other)
        }) as i32)
            == (false as i32))
    );
    assert!(
        ((({
            let _other: *const S = (&mut s as *mut S).cast_const();
            S::copy_if_different_const(&raw mut s, _other)
        }) as i32)
            == (false as i32))
    );
    object!(other, S::constructor_1(22));
    assert!(((S::copy_if_different(&raw mut s, (&mut other as *mut S),) as i32) == (true as i32)));
    assert!(((s.a_) == (other.a_)));
    assert!(((s.self__) == (other.self__)));
    object!(u, S::constructor_2(1, Pointer::bind((&mut s as *mut S))));
    assert!(((u.self__) == (&mut s as *mut S)));
    object!(s_const, S::constructor_1(100));
    object!(
        u1,
        S::constructor_3(1, Pointer::bind((&s_const as *const S)))
    );
    assert!((u1.self__).is_null());
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
