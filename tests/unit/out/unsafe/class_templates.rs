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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct MyContainer_int_ {
    vec_: CxxVector<i32>,
}
impl MyContainer_int_ {
    pub unsafe fn empty(this: *const Self) -> bool {
        return CxxVector::empty((&(*this).vec_).bind_lvalue_const());
    }
    pub unsafe fn size(this: *const Self) -> usize {
        return CxxVector::size((&(*this).vec_).bind_lvalue_const());
    }
    pub unsafe fn back_4(this: *mut Self) -> *mut i32 {
        return &mut *CxxVector::back((&mut (*this).vec_).bind_lvalue());
    }
    pub unsafe fn pop_back(this: *mut Self) {
        CxxVector::pop_back((&mut (*this).vec_).bind_lvalue());
        return;
    }
    pub unsafe fn push_back(this: *mut Self, item: *const i32) {
        CxxVector::push_back(
            (&mut (*this).vec_).bind_lvalue(),
            (item).bind_lvalue_const(),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).vec_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct MyContainer_char_ {
    vec_: CxxVector<libc::c_char>,
}
impl MyContainer_char_ {
    pub unsafe fn empty(this: *const Self) -> bool {
        return CxxVector::empty((&(*this).vec_).bind_lvalue_const());
    }
    pub unsafe fn size(this: *const Self) -> usize {
        return CxxVector::size((&(*this).vec_).bind_lvalue_const());
    }
    pub unsafe fn back_4(this: *mut Self) -> *mut libc::c_char {
        return &mut *CxxVector::back((&mut (*this).vec_).bind_lvalue());
    }
    pub unsafe fn pop_back(this: *mut Self) {
        CxxVector::pop_back((&mut (*this).vec_).bind_lvalue());
        return;
    }
    pub unsafe fn push_back(this: *mut Self, item: *const libc::c_char) {
        CxxVector::push_back(
            (&mut (*this).vec_).bind_lvalue(),
            (item).bind_lvalue_const(),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).vec_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct MyContainer_float_ {
    vec_: CxxVector<f32>,
}
impl MyContainer_float_ {
    pub unsafe fn empty(this: *const Self) -> bool {
        return CxxVector::empty((&(*this).vec_).bind_lvalue_const());
    }
    pub unsafe fn size(this: *const Self) -> usize {
        return CxxVector::size((&(*this).vec_).bind_lvalue_const());
    }
    pub unsafe fn back_4(this: *mut Self) -> *mut f32 {
        return &mut *CxxVector::back((&mut (*this).vec_).bind_lvalue());
    }
    pub unsafe fn pop_back(this: *mut Self) {
        CxxVector::pop_back((&mut (*this).vec_).bind_lvalue());
        return;
    }
    pub unsafe fn push_back(this: *mut Self, item: *const f32) {
        CxxVector::push_back(
            (&mut (*this).vec_).bind_lvalue(),
            (item).bind_lvalue_const(),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        DefaultConstructible::default_constructor((&raw mut (*this).vec_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Boxed_short_ {
    pub value: i16,
}
impl Boxed_short_ {
    pub unsafe fn twice(mut v: i16) -> i16 {
        return (((v as i32) + (v as i32)) as i16);
    }
    pub unsafe fn plus(this: *const Self, mut other: i16) -> i16 {
        return ((((*this).value as i32) + (other as i32)) as i16);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Boxed_int_ {
    pub value: i32,
}
impl Boxed_int_ {
    pub unsafe fn twice(mut v: i32) -> i32 {
        return ((v) + (v));
    }
    pub unsafe fn plus(this: *const Self, mut other: i32) -> i32 {
        return (((*this).value) + (other));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Boxed_long_ {
    pub value: i64,
}
impl Boxed_long_ {
    pub unsafe fn twice(mut v: i64) -> i64 {
        return ((v) + (v));
    }
    pub unsafe fn plus(this: *const Self, mut other: i64) -> i64 {
        return (((*this).value) + (other));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Outer_int__Inner_int_ {
    pub t: i32,
    pub u: i32,
}
impl Outer_int__Inner_int_ {
    pub unsafe fn sum(this: *const Self) -> i32 {
        return (((*this).t as i32) + ((*this).u as i32));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Outer_int_ {
    pub v: i32,
}
impl Outer_int_ {
    pub unsafe fn with(this: *const Self, mut n: i32) -> Outer_int__Inner_int_ {
        return Outer_int__Inner_int_ { t: (*this).v, u: n };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Outer_long__Inner_int_ {
    pub t: i64,
    pub u: i32,
}
impl Outer_long__Inner_int_ {
    pub unsafe fn sum(this: *const Self) -> i32 {
        return (((*this).t as i32) + ((*this).u as i32));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Outer_long__Inner_char_ {
    pub t: i64,
    pub u: libc::c_char,
}
impl Outer_long__Inner_char_ {
    pub unsafe fn sum(this: *const Self) -> i32 {
        return (((*this).t as i32) + ((*this).u as i32));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Outer_long_ {
    pub v: i64,
}
impl Outer_long_ {
    pub unsafe fn with(this: *const Self, mut n: i32) -> Outer_long__Inner_int_ {
        return Outer_long__Inner_int_ { t: (*this).v, u: n };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial, Conversions)]
#[conversions(copy, move)]
pub struct Elem {
    pub i: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(ev, (CxxVector<Elem>), |ev| {
        DefaultConstructible::default_constructor((ev))
    });
    CxxVector::push_back_rvalue(
        (&mut ev).bind_lvalue(),
        (&mut (Elem { i: 2 })).bind_rvalue(),
    );
    assert!((((*CxxVector::element((&mut ev).bind_lvalue(), 0_usize)).i) == (2)));
    assert!(((Boxed_short_::twice(2_i16,) as i32) == (4)));
    let mut oi: Outer_int_ = Outer_int_ { v: 3 };
    {
        temporary!(__tmp_0: Outer_int__Inner_int_ = ZeroInitialization::zero_init());
        assert!(
            ((Outer_int__Inner_int_::sum(
                &(*(temporary!(__tmp_0 = Outer_int_::with(&raw const oi, 4,)))),
            )) == (7))
        )
    };
    let mut ol: Outer_long_ = Outer_long_ { v: 5_i64 };
    let mut ic: Outer_long__Inner_char_ = Outer_long__Inner_char_ {
        t: 6_i64,
        u: ('a' as libc::c_char),
    };
    {
        temporary!(__tmp_1: Outer_long__Inner_int_ = ZeroInitialization::zero_init());
        assert!(
            ((Outer_long__Inner_int_::sum(
                &(*(temporary!(__tmp_1 = Outer_long_::with(&raw const ol, 2,)))),
            )) == (7))
        )
    };
    assert!(
        ((Outer_long__Inner_char_::sum(&raw const ic,)) == ((6) + (('a' as libc::c_char) as i32)))
    );
    assert!(((Boxed_int_::twice(3,)) == (6)));
    let mut bi: Boxed_int_ = Boxed_int_ { value: 4 };
    assert!(((Boxed_int_::plus(&raw const bi, 5,)) == (9)));
    assert!(((Boxed_long_::twice(10_i64,)) == (20_i64)));
    let mut bl: Boxed_long_ = Boxed_long_ { value: 7_i64 };
    assert!(((Boxed_long_::plus(&raw const bl, 1_i64,)) == (8_i64)));
    object!(imc, MyContainer_int_::constructor_1());
    assert!(MyContainer_int_::empty(&raw const imc,));
    {
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_2 = 1);
            MyContainer_int_::push_back(&raw mut imc, &mut __tmp_2)
        })
    };
    assert!(
        ((MyContainer_int_::size(&raw const imc,)) == (1_usize))
            && ((*MyContainer_int_::back_4(&raw mut imc,)) == (1))
    );
    MyContainer_int_::pop_back(&raw mut imc);
    assert!(MyContainer_int_::empty(&raw const imc,));
    object!(cmc, MyContainer_char_::constructor_1());
    assert!(MyContainer_char_::empty(&raw const cmc,));
    {
        temporary!(__tmp_3: libc::c_char = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_3 = ('a' as libc::c_char));
            MyContainer_char_::push_back(&raw mut cmc, &mut __tmp_3)
        })
    };
    assert!(
        ((MyContainer_char_::size(&raw const cmc,)) == (1_usize))
            && (((*MyContainer_char_::back_4(&raw mut cmc,)) as i32)
                == (('a' as libc::c_char) as i32))
    );
    MyContainer_char_::pop_back(&raw mut cmc);
    assert!(MyContainer_char_::empty(&raw const cmc,));
    object!(fmc, MyContainer_float_::constructor_1());
    assert!(MyContainer_float_::empty(&raw const fmc,));
    {
        temporary!(__tmp_4: f32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_4 = (1_f64 as f32));
            MyContainer_float_::push_back(&raw mut fmc, &mut __tmp_4)
        })
    };
    assert!(
        ((MyContainer_float_::size(&raw const fmc,)) == (1_usize))
            && (((*MyContainer_float_::back_4(&raw mut fmc,)) as f64) == (1_f64))
    );
    MyContainer_float_::pop_back(&raw mut fmc);
    assert!(MyContainer_float_::empty(&raw const fmc,));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
