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
#[derive(CppRecord, DefaultInitializable, Memberwise, Swappable)]
#[memberwise(move_constructor, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1, i32)]
pub struct S {
    pub v: CxxVector<i32>,
    pub n: [i32; 2],
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        Constructor::constructor(
            (&raw mut (*this).v),
            ((x as usize), (&mut x).bind_lvalue_const()),
        );
        (&raw mut (*this).n).write([x, ((x) + (1))]);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
pub struct T {
    pub v: CxxVector<i32>,
}
impl T {
    pub unsafe fn size(this: LvalueRef<Const<T>>) -> i32 {
        let this = (this.as_ptr() as *const T);
        return ((CxxVector::size((&(*this).v).bind_lvalue_const())) as i32);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).v));
    }
}
pub unsafe fn sum_0(s: LvalueRef<Const<S>>) -> i32 {
    let s = (s.as_ptr() as *const S);
    return ((((CxxVector::size((&(*s).v).bind_lvalue_const())) as i32) + ((*s).n[(0) as usize]))
        + ((*s).n[(1) as usize]));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(s, S::constructor_1(2));
    assert!(((sum_0(LvalueRef::bind(&s,))) == (7)));
    assert!(((shuffle_1(3,)) == (10)));
    object!(t, (T), |t| {
        Constructor::constructor(
            (&raw mut (*t).v),
            (
                (&mut (CxxInitializerList::new((&mut ([1, 2]) as *const i32), 2)))
                    .bind_parameter_object(),
            ),
        );
    });
    assert!(((T::size(LvalueRef::bind(&raw const t),)) == (2)));
    return 0;
}
impl S {}
impl T {}
pub unsafe fn shuffle_1(mut x: i32) -> i32 {
    object!(a, S::constructor_1(x));
    object!(b, (S), |b| <S as MoveConstructible>::move_constructor(
        b,
        RvalueRef::bind(&mut a)
    ));
    assert!(CxxVector::empty((&mut a.v).bind_lvalue_const()));
    object!(c, S::constructor_1(1));
    ((assign!(c = RvalueRef(b))).as_ptr() as *mut S);
    assert!(CxxVector::empty((&mut b.v).bind_lvalue_const()));
    object!(t, (T), |t| {
        Constructor::constructor(
            (&raw mut (*t).v),
            (
                (&mut (CxxInitializerList::new((&mut ([1]) as *const i32), 1)))
                    .bind_parameter_object(),
            ),
        );
    });
    object!(u, (T), |u| <T as MoveConstructible>::move_constructor(
        u,
        RvalueRef::bind(&mut t)
    ));
    object!(w, T::constructor_1());
    ((assign!(w = RvalueRef(u))).as_ptr() as *mut T);
    assert!(
        (((T::size(LvalueRef::bind(&raw const t),)) == (0))
            && ((T::size(LvalueRef::bind(&raw const u),)) == (0)))
            && ((T::size(LvalueRef::bind(&raw const w),)) == (1))
    );
    return sum_0(LvalueRef::bind(&c));
}
pub unsafe fn __cpp2rust_init_globals() {}
