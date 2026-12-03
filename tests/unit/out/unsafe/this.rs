extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct S {
    pub a_: i32,
    pub self__: *mut S,
}
impl S {
    pub unsafe fn returns_this_reference(this: *mut Self) -> *mut S {
        return &mut (*this);
    }
    pub unsafe fn returns_this_pointer(this: *mut Self) -> *mut S {
        return this;
    }
    pub unsafe fn inc(this: *mut Self) -> *mut S {
        (*this).a_.postfix_inc();
        return &mut (*this);
    }
    pub unsafe fn set_from_this(this: *mut Self) {
        (*this).a_ = (((*this).a_) + (1));
    }
    pub unsafe fn get(this: *mut Self) -> i32 {
        return (*this).a_;
    }
    pub unsafe fn twice(this: *mut Self) -> i32 {
        return ((unsafe { S::get(this) }) * (2));
    }
    pub unsafe fn link(this: *mut Self) {
        (*this).self__ = this;
    }
    pub unsafe fn bump_me(this: *mut Self) {
        (unsafe { bump_0(this) });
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
            let mut __v: S = <S>::zero_init();
            <S as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (0,));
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
impl ConstructibleFromUnsafe<(i32,)> for S {
    unsafe fn constructor(this: *mut Self, (mut a,): (i32,)) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).self__).write(std::ptr::null_mut());
    }
}
impl ConvertibleToUnsafe<S> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for S {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <S as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<S> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for S {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <S as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<S> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(i32, *mut S)> for S {
    unsafe fn constructor(this: *mut Self, (mut a, mut other): (i32, *mut S)) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).self__).write(std::ptr::null_mut());
        if ((this) == (other)) {
            (*this).self__ = std::ptr::null_mut();
        } else {
            (*this).self__ = other;
        }
    }
}
impl ConstructibleFromUnsafe<(i32, *const S)> for S {
    unsafe fn constructor(this: *mut Self, (mut a, mut other): (i32, *const S)) {
        (&raw mut (*this).a_).write(a);
        (&raw mut (*this).self__).write(std::ptr::null_mut());
        if (((this).cast_const()) == (other)) {
            (*this).self__ = std::ptr::null_mut();
        }
    }
}
pub unsafe fn bump_0(mut p: *mut S) {
    (*p).a_.postfix_inc();
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct D {
    pub a_: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for D {
    unsafe fn constructor(this: *mut Self, (mut a,): (i32,)) {
        (&raw mut (*this).a_).write(a);
        (*this).a_ *= 2;
    }
}
impl ConvertibleToUnsafe<D> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for D {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <D as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<D> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for D {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <D as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<D> for RvalueRefUnsafe<i32> {}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object_unsafe!(s, S, (i32,), (1,));
    let ref_: *mut S = (unsafe { S::returns_this_reference(&raw mut s) });
    (*ref_).a_.postfix_inc();
    assert!(((s.a_) == (2)));
    let mut ptr: *mut S = (unsafe { S::returns_this_pointer(&raw mut s) });
    (*ptr).a_.postfix_inc();
    assert!(((s.a_) == (3)));
    (unsafe {
        S::inc(&raw mut (*(unsafe { S::inc(&raw mut (*(unsafe { S::inc(&raw mut s) }))) })))
    });
    assert!(((s.a_) == (6)));
    (unsafe { S::set_from_this(&raw mut s) });
    assert!(((s.a_) == (7)));
    assert!(((unsafe { S::twice(&raw mut s,) }) == (14)));
    (unsafe { S::link(&raw mut s) });
    assert!(((s.self__) == (&mut s as *mut S)));
    (*s.self__).a_.postfix_inc();
    assert!(((s.a_) == (8)));
    (unsafe { S::bump_me(&raw mut s) });
    assert!(((s.a_) == (9)));
    object_unsafe!(d, D, (i32,), (3,));
    assert!(((d.a_) == (6)));
    let cr: *const S = (unsafe { S::cref(&raw const s) });
    assert!((((*cr).a_) == (9)));
    object_unsafe!(t, S, (i32,), (0,));
    assert!(
        (unsafe {
            let _o: *const S = (&mut s as *mut S).cast_const();
            S::is(&raw const s, _o)
        })
    );
    assert!(!(unsafe { S::is(&raw const s, (&mut t as *mut S).cast_const(),) }));
    let mut p: *mut S = {
        let __p: *mut S = Box::leak(Box::new(<S>::zero_init()));
        <S as ConstructibleFromUnsafe<(i32,)>>::constructor(__p, (1,));
        __p
    };
    let mut q: *mut S = (unsafe { S::returns_this_pointer(&raw mut (*p)) });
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
        <S as ConstructibleFromUnsafe<(i32,)>>::constructor(__p, (5,));
        __p
    };
    (unsafe { S::destroy(&raw mut (*h)) });
    (unsafe { S::reset(&raw mut s) });
    assert!(((s.a_) == (0)));
    assert!((s.self__).is_null());
    assert!(
        (((unsafe {
            let _other: *mut S = (&mut s as *mut S);
            S::copy_if_different(&raw mut s, _other)
        }) as i32)
            == (false as i32))
    );
    assert!(
        (((unsafe {
            let _other: *const S = (&mut s as *mut S).cast_const();
            S::copy_if_different_const(&raw mut s, _other)
        }) as i32)
            == (false as i32))
    );
    object_unsafe!(other, S, (i32,), (22,));
    assert!(
        (((unsafe { S::copy_if_different(&raw mut s, (&mut other as *mut S),) }) as i32)
            == (true as i32))
    );
    assert!(((s.a_) == (other.a_)));
    assert!(((s.self__) == (other.self__)));
    object_unsafe!(u, S, (i32, *mut S,), (1, (&mut s as *mut S),));
    assert!(((u.self__) == (&mut s as *mut S)));
    let s_const: S = {
        let mut __v: S = <S>::zero_init();
        <S as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (100,));
        __v
    };
    object_unsafe!(u1, S, (i32, *const S,), (1, (&s_const as *const S),));
    assert!((u1.self__).is_null());
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
