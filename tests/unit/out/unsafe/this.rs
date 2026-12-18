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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, i32 , *mut S )]
#[constructor(constructor_3, i32 , *const S )]
pub struct S {
    pub a_: i32,
    pub self__: *mut S,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut a: i32) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).self__).write(std::ptr::null_mut());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut a: i32, mut other: *mut S) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).self__).write(std::ptr::null_mut());
        if ((this) == (other)) {
            (*this).self__ = std::ptr::null_mut();
        } else {
            (*this).self__ = other;
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, mut a: i32, mut other: *const S) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).self__).write(std::ptr::null_mut());
        if (((this).cast_const()) == (other)) {
            (*this).self__ = std::ptr::null_mut();
        }
    }
    pub unsafe fn returns_this_reference(this: LvalueRef<Self>) -> LvalueRef<S> {
        let this = (this.as_ptr() as *mut S);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn returns_this_pointer(this: LvalueRef<Self>) -> *mut S {
        let this = (this.as_ptr() as *mut S);
        return this;
    }
    pub unsafe fn inc(this: LvalueRef<Self>) -> LvalueRef<S> {
        let this = (this.as_ptr() as *mut S);
        (*this).a_.postfix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn set_from_this(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut S);
        (*this).a_ = (((*this).a_) + (1));
    }
    pub unsafe fn get(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut S);
        return (*this).a_;
    }
    pub unsafe fn twice(this: LvalueRef<Self>) -> i32 {
        let this = (this.as_ptr() as *mut S);
        return ((S::get(LvalueRef::bind(this))) * (2));
    }
    pub unsafe fn link(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut S);
        (*this).self__ = this;
    }
    pub unsafe fn bump_me(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut S);
        bump_0(this);
    }
    pub unsafe fn cref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<S>> {
        let this = (this.as_ptr() as *const S);
        return LvalueRef::bind(&(*this));
    }
    pub unsafe fn is(this: LvalueRef<Const<Self>>, mut o: *const S) -> bool {
        let this = (this.as_ptr() as *const S);
        return ((o) == (this));
    }
    pub unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut S);
        {
            let __p = this;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut S);
        (*this) = {
            let mut __v: S = ZeroInitialization::zero_init();
            S::constructor_1(&raw mut __v, 0);
            __v
        };
    }
    pub unsafe fn copy_if_different_const(this: LvalueRef<Self>, mut other: *const S) -> bool {
        let this = (this.as_ptr() as *mut S);
        if (((this).cast_const()) == (other)) {
            return false;
        }
        (*this).a_ = (*other).a_;
        (*this).self__ = (*other).self__;
        return true;
    }
    pub unsafe fn copy_if_different(this: LvalueRef<Self>, mut other: *mut S) -> bool {
        let this = (this.as_ptr() as *mut S);
        if ((this) == (other)) {
            return false;
        }
        (*this).a_ = (*other).a_;
        (*this).self__ = (*other).self__;
        return true;
    }
}
pub unsafe fn bump_0(mut p: *mut S) {
    (*p).a_.postfix_inc();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, DefaultConstructible, TriviallyCopyable, Constructors)]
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
    let ref_: *mut S =
        ((S::returns_this_reference(LvalueRef::bind(&raw mut s))).as_ptr() as *mut S);
    (*ref_).a_.postfix_inc();
    assert!(((s.a_) == (2)));
    let mut ptr: *mut S = S::returns_this_pointer(LvalueRef::bind(&raw mut s));
    (*ptr).a_.postfix_inc();
    assert!(((s.a_) == (3)));
    S::inc(LvalueRef::bind(
        &raw mut (*((S::inc(LvalueRef::bind(
            &raw mut (*((S::inc(LvalueRef::bind(&raw mut s))).as_ptr() as *mut S)),
        )))
        .as_ptr() as *mut S)),
    ));
    assert!(((s.a_) == (6)));
    S::set_from_this(LvalueRef::bind(&raw mut s));
    assert!(((s.a_) == (7)));
    assert!(((S::twice(LvalueRef::bind(&raw mut s),)) == (14)));
    S::link(LvalueRef::bind(&raw mut s));
    assert!(((s.self__) == (&mut s as *mut S)));
    (*s.self__).a_.postfix_inc();
    assert!(((s.a_) == (8)));
    S::bump_me(LvalueRef::bind(&raw mut s));
    assert!(((s.a_) == (9)));
    object!(d, D::constructor_1(3));
    assert!(((d.a_) == (6)));
    let cr: *const S = ((S::cref(LvalueRef::bind(&raw const s))).as_ptr() as *const S);
    assert!((((*cr).a_) == (9)));
    object!(t, S::constructor_1(0));
    assert!(
        ({
            let _o: *const S = (&mut s as *mut S).cast_const();
            S::is(LvalueRef::bind(&raw const s), _o)
        })
    );
    assert!(
        (!(S::is(
            LvalueRef::bind(&raw const s),
            (&mut t as *mut S).cast_const(),
        )))
    );
    let mut p: *mut S = {
        let __p: *mut S = Box::leak(Box::new(<S>::zero_init()));
        S::constructor_1(__p, 1);
        __p
    };
    let mut q: *mut S = S::returns_this_pointer(LvalueRef::bind(&raw mut (*p)));
    (*q).a_.postfix_inc();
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
    S::destroy(LvalueRef::bind(&raw mut (*h)));
    S::reset(LvalueRef::bind(&raw mut s));
    assert!(((s.a_) == (0)));
    assert!(((s.self__).is_null()));
    assert!(
        ((({
            let _other: *mut S = (&mut s as *mut S);
            S::copy_if_different(LvalueRef::bind(&raw mut s), _other)
        }) as i32)
            == (false as i32))
    );
    assert!(
        ((({
            let _other: *const S = (&mut s as *mut S).cast_const();
            S::copy_if_different_const(LvalueRef::bind(&raw mut s), _other)
        }) as i32)
            == (false as i32))
    );
    object!(other, S::constructor_1(22));
    assert!(
        ((S::copy_if_different(LvalueRef::bind(&raw mut s), (&mut other as *mut S),) as i32)
            == (true as i32))
    );
    assert!(((s.a_) == (other.a_)));
    assert!(((s.self__) == (other.self__)));
    object!(u, S::constructor_2(1, (&mut s as *mut S)));
    assert!(((u.self__) == (&mut s as *mut S)));
    object!(s_const, S::constructor_1(100));
    object!(u1, S::constructor_3(1, (&s_const as *const S)));
    assert!(((u1.self__).is_null()));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
