extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, CppFromUnsafe, Default)]
#[cpp_from(i32, new_1, value)]
pub struct S {
    pub a_: i32,
    pub self__: *mut S,
}
impl S {
    pub unsafe fn new_1(&mut self, mut a: i32) {
        (self as *mut Self).write(S {
            a_: a,
            self__: std::ptr::null_mut(),
        });
    }
    pub unsafe fn new_2(&mut self, mut a: i32, mut other: *mut S) {
        (self as *mut Self).write(S {
            a_: a,
            self__: std::ptr::null_mut(),
        });
        if ((self as *mut S) == (other)) {
            self.self__ = std::ptr::null_mut();
        } else {
            self.self__ = other;
        }
    }
    pub unsafe fn new_3(&mut self, mut a: i32, mut other: *const S) {
        (self as *mut Self).write(S {
            a_: a,
            self__: std::ptr::null_mut(),
        });
        if (((self as *mut S).cast_const()) == (other)) {
            self.self__ = std::ptr::null_mut();
        }
    }
    pub unsafe fn returns_this_reference(&mut self) -> *mut S {
        return &mut (*(self as *mut S));
    }
    pub unsafe fn returns_this_pointer(&mut self) -> *mut S {
        return (self as *mut S);
    }
    pub unsafe fn inc(&mut self) -> *mut S {
        self.a_.postfix_inc();
        return &mut (*(self as *mut S));
    }
    pub unsafe fn set_from_this(&mut self) {
        self.a_ = ((self.a_) + (1));
    }
    pub unsafe fn get(&mut self) -> i32 {
        return self.a_;
    }
    pub unsafe fn twice(&mut self) -> i32 {
        return ((unsafe { S::get(self) }) * (2));
    }
    pub unsafe fn link(&mut self) {
        self.self__ = (self as *mut S);
    }
    pub unsafe fn bump_me(&mut self) {
        (unsafe { bump_0((self as *mut S)) });
    }
    pub unsafe fn cref(&self) -> *const S {
        return &(*(self as *const S));
    }
    pub unsafe fn is(&self, mut o: *const S) -> bool {
        return ((o) == (self as *const S));
    }
    pub unsafe fn destroy(&mut self) {
        {
            let __p = (self as *mut S);
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn reset(&mut self) {
        (*(self as *mut S)) = {
            let mut __v = ::std::mem::MaybeUninit::<S>::uninit();
            S::new_1(&mut *__v.as_mut_ptr(), { 0 });
            __v.assume_init()
        };
    }
    pub unsafe fn copy_if_different_const(&mut self, mut other: *const S) -> bool {
        if (((self as *mut S).cast_const()) == (other)) {
            return false;
        }
        self.a_ = (*other).a_;
        self.self__ = (*other).self__;
        return true;
    }
    pub unsafe fn copy_if_different(&mut self, mut other: *mut S) -> bool {
        if ((self as *mut S) == (other)) {
            return false;
        }
        self.a_ = (*other).a_;
        self.self__ = (*other).self__;
        return true;
    }
}
pub unsafe fn bump_0(mut p: *mut S) {
    (*p).a_.postfix_inc();
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, CppFromUnsafe, Default)]
#[cpp_from(i32, new, value)]
pub struct D {
    pub a_: i32,
}
impl D {
    pub unsafe fn new(&mut self, mut a: i32) {
        (self as *mut Self).write(D { a_: a });
        self.a_ *= 2;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: S = {
        let mut __v = ::std::mem::MaybeUninit::<S>::uninit();
        S::new_1(&mut *__v.as_mut_ptr(), { 1 });
        __v.assume_init()
    };
    let ref_: *mut S = (unsafe { S::returns_this_reference(&mut s) });
    (*ref_).a_.postfix_inc();
    assert!(((s.a_) == (2)));
    let mut ptr: *mut S = (unsafe { S::returns_this_pointer(&mut s) });
    (*ptr).a_.postfix_inc();
    assert!(((s.a_) == (3)));
    (unsafe { S::inc(&mut (*(unsafe { S::inc(&mut (*(unsafe { S::inc(&mut s) }))) }))) });
    assert!(((s.a_) == (6)));
    (unsafe { S::set_from_this(&mut s) });
    assert!(((s.a_) == (7)));
    assert!(((unsafe { S::twice(&mut s,) }) == (14)));
    (unsafe { S::link(&mut s) });
    assert!(((s.self__) == (&mut s as *mut S)));
    (*s.self__).a_.postfix_inc();
    assert!(((s.a_) == (8)));
    (unsafe { S::bump_me(&mut s) });
    assert!(((s.a_) == (9)));
    let mut d: D = {
        let mut __v = ::std::mem::MaybeUninit::<D>::uninit();
        D::new(&mut *__v.as_mut_ptr(), { 3 });
        __v.assume_init()
    };
    assert!(((d.a_) == (6)));
    let cr: *const S = (unsafe { S::cref(&s) });
    assert!((((*cr).a_) == (9)));
    let mut t: S = {
        let mut __v = ::std::mem::MaybeUninit::<S>::uninit();
        S::new_1(&mut *__v.as_mut_ptr(), { 0 });
        __v.assume_init()
    };
    assert!(
        (unsafe {
            let _o: *const S = (&mut s as *mut S).cast_const();
            S::is(&s, _o)
        })
    );
    assert!(!(unsafe { S::is(&s, (&mut t as *mut S).cast_const(),) }));
    let mut p: *mut S = (Box::leak(Box::new({
        let mut __v = ::std::mem::MaybeUninit::<S>::uninit();
        S::new_1(&mut *__v.as_mut_ptr(), { 1 });
        __v.assume_init()
    })) as *mut S);
    let mut q: *mut S = (unsafe { S::returns_this_pointer(&mut (*p)) });
    (*q).a_.postfix_inc();
    assert!((((*p).a_) == (2)));
    {
        let __p = p;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(__p))
        }
    };
    let mut h: *mut S = (Box::leak(Box::new({
        let mut __v = ::std::mem::MaybeUninit::<S>::uninit();
        S::new_1(&mut *__v.as_mut_ptr(), { 5 });
        __v.assume_init()
    })) as *mut S);
    (unsafe { S::destroy(&mut (*h)) });
    (unsafe { S::reset(&mut s) });
    assert!(((s.a_) == (0)));
    assert!((s.self__).is_null());
    assert!(
        (((unsafe {
            let _other: *mut S = (&mut s as *mut S);
            S::copy_if_different(&mut s, _other)
        }) as i32)
            == (false as i32))
    );
    assert!(
        (((unsafe {
            let _other: *const S = (&mut s as *mut S).cast_const();
            S::copy_if_different_const(&mut s, _other)
        }) as i32)
            == (false as i32))
    );
    let mut other: S = {
        let mut __v = ::std::mem::MaybeUninit::<S>::uninit();
        S::new_1(&mut *__v.as_mut_ptr(), { 22 });
        __v.assume_init()
    };
    assert!(
        (((unsafe { S::copy_if_different(&mut s, (&mut other as *mut S),) }) as i32)
            == (true as i32))
    );
    assert!(((s.a_) == (other.a_)));
    assert!(((s.self__) == (other.self__)));
    let mut u: S = {
        let mut __v = ::std::mem::MaybeUninit::<S>::uninit();
        S::new_2(&mut *__v.as_mut_ptr(), { 1 }, { (&mut s as *mut S) });
        __v.assume_init()
    };
    assert!(((u.self__) == (&mut s as *mut S)));
    let s_const: S = {
        let mut __v = ::std::mem::MaybeUninit::<S>::uninit();
        S::new_1(&mut *__v.as_mut_ptr(), { 100 });
        __v.assume_init()
    };
    let mut u1: S = {
        let mut __v = ::std::mem::MaybeUninit::<S>::uninit();
        S::new_3(&mut *__v.as_mut_ptr(), { 1 }, { (&s_const as *const S) });
        __v.assume_init()
    };
    assert!((u1.self__).is_null());
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
