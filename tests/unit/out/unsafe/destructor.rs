#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut global_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct S {
    __empty: u8,
}
impl Destructible for S {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut S);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)).postfix_inc();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Destructible, Memberwise, MoveAssignable,
)]
#[memberwise(copy_assign)]
pub struct Defaulted {
    pub s: S,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Middle {
    pub s: S,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Outer {
    pub m: Middle,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct ArrayMember {
    pub items: [S; 3],
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct EmptyBody {
    pub s: S,
}
impl Destructible for EmptyBody {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut EmptyBody);
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).s));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Templated_char_ {
    pub v: libc::c_char,
}
impl Destructible for Templated_char_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Templated_char_);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) as usize)
                .wrapping_add((::std::mem::size_of::<libc::c_char>() as usize))) as i32;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Templated_int_ {
    pub v: i32,
}
impl Destructible for Templated_int_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Templated_int_);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) as usize)
                .wrapping_add((::std::mem::size_of::<i32>() as usize))) as i32;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Copied {
    pub v: i32,
}
impl Destructible for Copied {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Copied);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)).postfix_inc();
    }
}
pub static mut order_1: std::cell::LazyCell<[i32; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 3] });
pub static mut order_count_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Tagged {
    pub tag: i32,
}
impl Destructible for Tagged {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Tagged);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut order_1))
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut order_count_2)).postfix_inc())
                as usize] = (*this).tag;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct Ordered {
    pub first: Tagged,
    pub dummy1: i32,
    pub second: Tagged,
    pub dummy2: i32,
    pub third: Tagged,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut s: S = <S>::default();
        let _dtor_s = DestroyGuard::new(&raw mut s);
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (1)));
    {
        let mut s: S = <S>::default();
        let _dtor_s = DestroyGuard::new(&raw mut s);
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (2)));
    {
        let mut d: Defaulted = <Defaulted>::default();
        let _dtor_d = DestroyGuard::new(&raw mut d);
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (3)));
    {
        let mut o: Outer = <Outer>::default();
        let _dtor_o = DestroyGuard::new(&raw mut o);
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (4)));
    {
        let mut am: ArrayMember = <ArrayMember>::default();
        let _dtor_am = DestroyGuard::new(&raw mut am);
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (7)));
    {
        let mut e: EmptyBody = <EmptyBody>::default();
        let _dtor_e = DestroyGuard::new(&raw mut e);
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (8)));
    {
        let mut tc: Templated_char_ = <Templated_char_>::default();
        let _dtor_tc = DestroyGuard::new(&raw mut tc);
        let mut ti: Templated_int_ = <Templated_int_>::default();
        let _dtor_ti = DestroyGuard::new(&raw mut ti);
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (13)));
    {
        let mut a: Copied = Copied { v: 5 };
        let _dtor_a = DestroyGuard::new(&raw mut a);
        let mut b: Copied = a.clone();
        let _dtor_b = DestroyGuard::new(&raw mut b);
        assert!(((b.v) == (5)));
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == (15)));
    {
        let mut o: Ordered = Ordered {
            first: Tagged { tag: 1 },
            dummy1: 0,
            second: Tagged { tag: 2 },
            dummy2: 0,
            third: Tagged { tag: 3 },
        };
        let _dtor_o = DestroyGuard::new(&raw mut o);
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut order_count_2)) == (3)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut order_1))[(0) as usize]) == (3)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut order_1))[(1) as usize]) == (2)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut order_1))[(2) as usize]) == (1)));
    let mut before: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut global_0));
    {
        let mut cs: S = <S>::default();
        let _dtor_cs = DestroyGuard::new(&raw mut cs);
    }
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut global_0)) == ((before) + (1))));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const global_0);
    std::cell::LazyCell::force(&*&raw const order_1);
    std::cell::LazyCell::force(&*&raw const order_count_2);
}
