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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Inner {
    pub a: i32,
    pub name: [libc::c_char; 8],
}
impl IsNothrowMoveConstructible for Inner {
    type Type = TrueType;
}
impl IsCopyConstructible for Inner {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Header {
    pub tag: i32,
    pub size: i16,
}
impl IsNothrowMoveConstructible for Header {
    type Type = TrueType;
}
impl IsCopyConstructible for Header {
    type Type = TrueType;
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct Outer {
    pub x: i32,
    pub inner: Inner,
    pub items: [Inner; 3],
    pub v: CxxVector<i32>,
    pub cursor: *mut i32,
    pub buf: [i32; 4],
}
impl Outer {
    pub unsafe fn next(this: *mut Self) -> i32 {
        return (*this).buf[((*this).x.postfix_inc()) as usize];
    }
    pub unsafe fn sum(this: *const Self) -> i32 {
        return (((*this).x) + ((*this).inner.a));
    }
    pub unsafe fn push(this: *mut Self, mut k: i32) {
        CxxVector::push_back_rvalue(
            (&mut (*this).v).bind_lvalue(),
            (&mut { ((k) + ((*this).x)) }).bind_rvalue(),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).x).write(0_i32);
        (&raw mut (*this).inner).write(<Inner>::default());
        (&raw mut (*this).items).write([<Inner>::default(); 3]);
        DefaultConstructible::default_constructor((&raw mut (*this).v));
        (&raw mut (*this).cursor).write(std::ptr::null_mut());
        (&raw mut (*this).buf).write([0_i32; 4]);
    }
}
impl IsNothrowMoveConstructible for Outer {
    type Type = TrueType;
}
impl IsCopyConstructible for Outer {
    type Type = TrueType;
}
pub unsafe fn set_0(mut p: *mut i32, mut value: i32) {
    (*p) = value;
}
pub unsafe fn bump_1(mut o: *mut Outer) -> i32 {
    (*o).x.postfix_inc();
    return 1;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(o, Outer, |o| {
        (&raw mut (*o).x).write(0_i32);
        (&raw mut (*o).inner).write(<Inner>::default());
        (&raw mut (*o).items).write([<Inner>::default(); 3]);
        DefaultConstructible::default_constructor((&raw mut (*o).v));
        (&raw mut (*o).cursor).write(std::ptr::null_mut());
        (&raw mut (*o).buf).write([0; 4]);
    });
    o.x = 1;
    let mut px: *mut i32 = (&mut o.x as *mut i32);
    (*px) = 2;
    assert!(((o.x) == (2)));
    let mut pa: *mut i32 = (&mut o.inner.a as *mut i32);
    set_0(pa, 3);
    assert!(((o.inner.a) == (3)));
    let mut pi: *mut i32 = (&mut o.items[(1) as usize].a as *mut i32);
    (*pi) = 4;
    assert!(((o.items[(1) as usize].a) == (4)));
    assert!(((&mut o.items[(0) as usize].a as *mut i32) != (pi)));
    let mut name: *mut libc::c_char = o.inner.name.as_mut_ptr();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                (*name.offset((i) as isize)) =
                    (((('a' as libc::c_char) as i32) + (i)) as libc::c_char);
            }
            i.prefix_inc();
        }
    }
    assert!(((libc::strlen((o.inner.name.as_mut_ptr()).cast_const())) == (3_usize)));
    assert!(
        ((name.offset((3) as isize)) == (&mut o.inner.name[(3) as usize] as *mut libc::c_char))
    );
    o.cursor = (&mut o.buf[(1) as usize] as *mut i32);
    (*o.cursor) = 5;
    (*o.cursor.postfix_inc()) += 1;
    assert!(
        ((o.buf[(1) as usize]) == (6)) && ((o.cursor) == (&mut o.buf[(2) as usize] as *mut i32))
    );
    o.x = 0;
    let mut first: i32 = Outer::next(&raw mut o);
    assert!(((first) == (0)) && ((o.x) == (1)));
    o.x = ((o.inner.a) + (bump_1((&mut o as *mut Outer))));
    assert!(((o.x) == (4)));
    ({
        let _k: i32 = o.inner.a;
        Outer::push(&raw mut o, _k)
    });
    assert!(
        ((CxxVector::size((&mut o.v).bind_lvalue_const())) == (1_usize))
            && ((*CxxVector::element((&mut o.v).bind_lvalue(), 0_usize)) == (7))
    );
    assert!(((Outer::sum(&raw const o,)) == (7)));
    let mut y: i32 = 0;
    {
        let mut __tmp_1 = { ((&mut o.items[(2) as usize].a as *mut i32) as *mut ::libc::c_void) };
        let mut __tmp_2 = { ((&mut o.items[(1) as usize].a as *mut i32) as *const ::libc::c_void) };
        if ::std::mem::size_of::<i32>() != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_2, __tmp_1, ::std::mem::size_of::<i32>())
        }
        __tmp_1
    };
    {
        let mut __tmp_3 = { ((&mut y as *mut i32) as *mut ::libc::c_void) };
        let mut __tmp_4 = { ((&mut o.items[(2) as usize].a as *mut i32) as *const ::libc::c_void) };
        if ::std::mem::size_of::<i32>() != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_4, __tmp_3, ::std::mem::size_of::<i32>())
        }
        __tmp_3
    };
    assert!(((y) == (4)));
    let mut bytes: [u8; 8] = [0_u8; 8];
    let mut view: *mut Header = (bytes.as_mut_ptr() as *mut Header);
    (*view).tag = 16909060;
    assert!(((bytes[(0) as usize] as i32) == (4)) || ((bytes[(3) as usize] as i32) == (4)));
    set_0((&mut (*view).tag as *mut i32), 0);
    assert!(((bytes[(0) as usize] as i32) == (0)) && ((bytes[(3) as usize] as i32) == (0)));
    (*view).size = 1_i16;
    assert!((((bytes[(4) as usize] as i32) + (bytes[(5) as usize] as i32)) == (1)));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
