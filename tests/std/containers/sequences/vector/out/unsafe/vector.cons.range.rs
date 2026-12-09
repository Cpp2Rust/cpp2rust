#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut constructions_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut moves_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_3, LvalueRef<Const<Foo >>)]
#[constructor(constructor_4, RvalueRef<Foo >)]
pub struct Foo {
    pub v: i32,
}
impl Foo {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, kv: LvalueRef<Const<(i32, i32)>>) {
        let kv = (kv.as_ptr() as *const (i32, i32));
        (&raw mut (*this).v).write((*kv).1);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<Foo>>) {
        let other = (other.as_ptr() as *const Foo);
        (&raw mut (*this).v).write((*other).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)).prefix_inc();
    }
    pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<Foo>) {
        let other = (other.as_ptr() as *mut Foo);
        (&raw mut (*this).v).write((*other).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)).prefix_inc();
    }
}
pub unsafe fn test_2() {
    let mut src: [i32; 5] = [1, 2, 3, 4, 5];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) = 0;
    object!(v, CxxVector<Foo>, |v| {
        Constructor::constructor((v), ());
        CxxVector::<Foo, CxxStdAllocator<Foo>>::insert_iterators(
            (v).bind_lvalue(),
            CxxVector::<Foo, CxxStdAllocator<Foo>>::end((v).bind_lvalue()),
            src.as_mut_ptr(),
            src.as_mut_ptr().offset((5) as isize),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                Foo::constructor_1(__return, (*__arg0));
            },
        );
    });
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (5_usize))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).v) == (1)))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 4_usize)).v) == (5))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (0)));
}
pub unsafe fn test_3() {
    let mut src: Map<i32, (i32, i32)> = Map::new();
    {
        let mut k: i32 = 1;
        'loop_: while ((k) <= (5)) {
            'for_body: {
                (*src.subscript(&k, || 0_i32)) = ((k) * (10));
            }
            k.prefix_inc();
        }
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) = 0;
    object!(v, CxxVector<Foo>, |v| {
        Constructor::constructor((v), ());
        CxxVector::<Foo, CxxStdAllocator<Foo>>::insert_iterators(
            (v).bind_lvalue(),
            CxxVector::<Foo, CxxStdAllocator<Foo>>::end((v).bind_lvalue()),
            src.begin(),
            src.end(),
            |__dst, __src| {
                let (__return, (__arg0,)) = (__dst, (__src,));
                Foo::constructor_2(__return, LvalueRef::bind(__arg0));
            },
        );
    });
    assert!(
        (((CxxVector::size((&mut v).bind_lvalue_const())) == (5_usize))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 0_usize)).v) == (10)))
            && (((*CxxVector::element((&mut v).bind_lvalue(), 4_usize)).v) == (50))
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut constructions_0)) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut moves_1)) == (0)));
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
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const constructions_0);
    std::cell::LazyCell::force(&*&raw const moves_1);
}
