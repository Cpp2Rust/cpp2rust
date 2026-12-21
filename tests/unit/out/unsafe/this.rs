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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct S {
    pub a_: i32,
    pub self__: *mut S,
}
impl S {
    pub unsafe fn constructor_1(self: *mut Self, mut a: i32) {
        (&raw mut (*self).a_).write(a);
        (&raw mut (*self).self__).write(std::ptr::null_mut());
    }
    pub unsafe fn constructor_2(self: *mut Self, mut a: i32, mut other: *mut S) {
        (&raw mut (*self).a_).write(a);
        (&raw mut (*self).self__).write(std::ptr::null_mut());
        if ((self) == (other)) {
            (*self).self__ = std::ptr::null_mut();
        } else {
            (*self).self__ = other;
        }
    }
    pub unsafe fn constructor_3(self: *mut Self, mut a: i32, mut other: *const S) {
        (&raw mut (*self).a_).write(a);
        (&raw mut (*self).self__).write(std::ptr::null_mut());
        if (((self).cast_const()) == (other)) {
            (*self).self__ = std::ptr::null_mut();
        }
    }
    pub unsafe fn returns_this_reference(self: LvalueRef<Self>) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn returns_this_pointer(self: LvalueRef<Self>) -> *mut S {
        let this = (self.as_ptr() as *mut S);
        return this;
    }
    pub unsafe fn inc(self: LvalueRef<Self>) -> LvalueRef<S> {
        let this = (self.as_ptr() as *mut S);
        (*this).a_.postfix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn set_from_this(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut S);
        (*this).a_ = (((*this).a_) + (1));
    }
    pub unsafe fn get(self: LvalueRef<Self>) -> i32 {
        let this = (self.as_ptr() as *mut S);
        return (*this).a_;
    }
    pub unsafe fn twice(self: LvalueRef<Self>) -> i32 {
        let this = (self.as_ptr() as *mut S);
        return ((this.bind_lvalue().get()) * (2));
    }
    pub unsafe fn link(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut S);
        (*this).self__ = this;
    }
    pub unsafe fn bump_me(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut S);
        bump_0(this);
    }
    pub unsafe fn cref(self: LvalueRef<Const<Self>>) -> LvalueRef<Const<S>> {
        let this = (self.as_ptr() as *const S);
        return LvalueRef::bind(&(*this));
    }
    pub unsafe fn is(self: LvalueRef<Const<Self>>, mut o: *const S) -> bool {
        let this = (self.as_ptr() as *const S);
        return ((o) == (this));
    }
    pub unsafe fn destroy_(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut S);
        {
            let __p = this;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn reset(self: LvalueRef<Self>) {
        let this = (self.as_ptr() as *mut S);
        (*this) = {
            let mut __v: S = ZeroInitialization::zero_init();
            S::constructor_1(&raw mut __v, 0);
            __v
        };
    }
    pub unsafe fn copy_if_different_const(self: LvalueRef<Self>, mut other: *const S) -> bool {
        let this = (self.as_ptr() as *mut S);
        if (((this).cast_const()) == (other)) {
            return false;
        }
        (*this).a_ = (*other).a_;
        (*this).self__ = (*other).self__;
        return true;
    }
    pub unsafe fn copy_if_different(self: LvalueRef<Self>, mut other: *mut S) -> bool {
        let this = (self.as_ptr() as *mut S);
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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct D {
    pub a_: i32,
}
impl D {
    pub unsafe fn constructor_1(self: *mut Self, mut a: i32) {
        (&raw mut (*self).a_).write(a);
        (*self).a_ *= 2;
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
    let ref_: *mut S = (((&raw mut s).bind_lvalue().returns_this_reference()).as_ptr() as *mut S);
    (*ref_).a_.postfix_inc();
    assert!(((s.a_) == (2)));
    let mut ptr: *mut S = (&raw mut s).bind_lvalue().returns_this_pointer();
    (*ptr).a_.postfix_inc();
    assert!(((s.a_) == (3)));
    (&raw mut (*(((&raw mut (*(((&raw mut s).bind_lvalue().inc()).as_ptr() as *mut S)))
        .bind_lvalue()
        .inc())
    .as_ptr() as *mut S)))
        .bind_lvalue()
        .inc();
    assert!(((s.a_) == (6)));
    (&raw mut s).bind_lvalue().set_from_this();
    assert!(((s.a_) == (7)));
    assert!((((&raw mut s).bind_lvalue().twice()) == (14)));
    (&raw mut s).bind_lvalue().link();
    assert!(((s.self__) == (&mut s as *mut S)));
    (*s.self__).a_.postfix_inc();
    assert!(((s.a_) == (8)));
    (&raw mut s).bind_lvalue().bump_me();
    assert!(((s.a_) == (9)));
    object!(d, D::constructor_1(3));
    assert!(((d.a_) == (6)));
    let cr: *const S = (((&raw const s).bind_lvalue_const().cref()).as_ptr() as *const S);
    assert!((((*cr).a_) == (9)));
    object!(t, S::constructor_1(0));
    assert!(
        ({
            let _o: *const S = (&mut s as *mut S).cast_const();
            (&raw const s).bind_lvalue_const().is(_o)
        })
    );
    assert!(
        (!((&raw const s)
            .bind_lvalue_const()
            .is((&mut t as *mut S).cast_const(),)))
    );
    let mut p: *mut S = {
        let __p: *mut S = Box::leak(Box::new(<S>::zero_init()));
        S::constructor_1(__p, 1);
        __p
    };
    let mut q: *mut S = (&raw mut (*p)).bind_lvalue().returns_this_pointer();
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
    (&raw mut (*h)).bind_lvalue().destroy_();
    (&raw mut s).bind_lvalue().reset();
    assert!(((s.a_) == (0)));
    assert!(((s.self__).is_null()));
    assert!(
        ((({
            let _other: *mut S = (&mut s as *mut S);
            (&raw mut s).bind_lvalue().copy_if_different(_other)
        }) as i32)
            == (false as i32))
    );
    assert!(
        ((({
            let _other: *const S = (&mut s as *mut S).cast_const();
            (&raw mut s).bind_lvalue().copy_if_different_const(_other)
        }) as i32)
            == (false as i32))
    );
    object!(other, S::constructor_1(22));
    assert!(
        (((&raw mut s)
            .bind_lvalue()
            .copy_if_different((&mut other as *mut S),) as i32)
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
