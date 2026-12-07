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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct MyContainer_int_ {
    vec_: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>,
}
impl MyContainer_int_ {
    pub unsafe fn empty(this: *const Self) -> bool {
        return UnsafeCxxVector::empty(
            (&(*this).vec_ as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                .bind(),
        );
    }
    pub unsafe fn size(this: *const Self) -> usize {
        return UnsafeCxxVector::size(
            (&(*this).vec_ as LvalueRef<Const<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>>)
                .bind(),
        );
    }
    pub unsafe fn back_4(this: *mut Self) -> *mut i32 {
        return &mut *UnsafeCxxVector::back(
            (&mut (*this).vec_ as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                .bind(),
        );
    }
    pub unsafe fn pop_back(this: *mut Self) {
        UnsafeCxxVector::pop_back(
            (&mut (*this).vec_ as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                .bind(),
        );
        return;
    }
    pub unsafe fn push_back(this: *mut Self, item: *const i32) {
        UnsafeCxxVector::push_back(
            (&mut (*this).vec_ as LvalueRef<UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>>>)
                .bind(),
            (item).bind(),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for MyContainer_int_ {
    fn default() -> Self {
        unsafe {
            MyContainer_int_ {
                vec_: {
                    let mut __v: UnsafeCxxVector<i32, UnsafeCxxStdAllocator<i32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct MyContainer_char_ {
    vec_: UnsafeCxxVector<libc::c_char, UnsafeCxxStdAllocator<libc::c_char>>,
}
impl MyContainer_char_ {
    pub unsafe fn empty(this: *const Self) -> bool {
        return UnsafeCxxVector::empty(
            (&(*this).vec_
                as LvalueRef<
                    Const<UnsafeCxxVector<libc::c_char, UnsafeCxxStdAllocator<libc::c_char>>>,
                >)
                .bind(),
        );
    }
    pub unsafe fn size(this: *const Self) -> usize {
        return UnsafeCxxVector::size(
            (&(*this).vec_
                as LvalueRef<
                    Const<UnsafeCxxVector<libc::c_char, UnsafeCxxStdAllocator<libc::c_char>>>,
                >)
                .bind(),
        );
    }
    pub unsafe fn back_4(this: *mut Self) -> *mut libc::c_char {
        return &mut *UnsafeCxxVector::back(
            (&mut (*this).vec_
                as LvalueRef<UnsafeCxxVector<libc::c_char, UnsafeCxxStdAllocator<libc::c_char>>>)
                .bind(),
        );
    }
    pub unsafe fn pop_back(this: *mut Self) {
        UnsafeCxxVector::pop_back(
            (&mut (*this).vec_
                as LvalueRef<UnsafeCxxVector<libc::c_char, UnsafeCxxStdAllocator<libc::c_char>>>)
                .bind(),
        );
        return;
    }
    pub unsafe fn push_back(this: *mut Self, item: *const libc::c_char) {
        UnsafeCxxVector::push_back(
            (&mut (*this).vec_
                as LvalueRef<UnsafeCxxVector<libc::c_char, UnsafeCxxStdAllocator<libc::c_char>>>)
                .bind(),
            (item).bind(),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for MyContainer_char_ {
    fn default() -> Self {
        unsafe {
            MyContainer_char_ {
                vec_: {
                    let mut __v: UnsafeCxxVector<
                        libc::c_char,
                        UnsafeCxxStdAllocator<libc::c_char>,
                    > = ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
#[repr(C)]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Conversions)]
#[conversions(copy, move)]
#[constructor(constructor_1)]
pub struct MyContainer_float_ {
    vec_: UnsafeCxxVector<f32, UnsafeCxxStdAllocator<f32>>,
}
impl MyContainer_float_ {
    pub unsafe fn empty(this: *const Self) -> bool {
        return UnsafeCxxVector::empty(
            (&(*this).vec_ as LvalueRef<Const<UnsafeCxxVector<f32, UnsafeCxxStdAllocator<f32>>>>)
                .bind(),
        );
    }
    pub unsafe fn size(this: *const Self) -> usize {
        return UnsafeCxxVector::size(
            (&(*this).vec_ as LvalueRef<Const<UnsafeCxxVector<f32, UnsafeCxxStdAllocator<f32>>>>)
                .bind(),
        );
    }
    pub unsafe fn back_4(this: *mut Self) -> *mut f32 {
        return &mut *UnsafeCxxVector::back(
            (&mut (*this).vec_ as LvalueRef<UnsafeCxxVector<f32, UnsafeCxxStdAllocator<f32>>>)
                .bind(),
        );
    }
    pub unsafe fn pop_back(this: *mut Self) {
        UnsafeCxxVector::pop_back(
            (&mut (*this).vec_ as LvalueRef<UnsafeCxxVector<f32, UnsafeCxxStdAllocator<f32>>>)
                .bind(),
        );
        return;
    }
    pub unsafe fn push_back(this: *mut Self, item: *const f32) {
        UnsafeCxxVector::push_back(
            (&mut (*this).vec_ as LvalueRef<UnsafeCxxVector<f32, UnsafeCxxStdAllocator<f32>>>)
                .bind(),
            (item).bind(),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for MyContainer_float_ {
    fn default() -> Self {
        unsafe {
            MyContainer_float_ {
                vec_: {
                    let mut __v: UnsafeCxxVector<f32, UnsafeCxxStdAllocator<f32>> =
                        ZeroInitialization::zero_init();
                    DefaultConstructible::default_constructor(&raw mut __v);
                    __v
                },
            }
        }
    }
}
#[repr(C)]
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
    let mut ev: UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>> = {
        let mut __v: UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>> =
            ZeroInitialization::zero_init();
        DefaultConstructible::default_constructor(&raw mut __v);
        __v
    };
    UnsafeCxxVector::push_back(
        (&mut ev as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
        (&mut { Elem { i: 2 } }).bind(),
    );
    assert!(
        ((*UnsafeCxxVector::element(
            (&mut ev as LvalueRef<UnsafeCxxVector<Elem, UnsafeCxxStdAllocator<Elem>>>).bind(),
            0_usize
        )
        .i) == (2))
    );
    assert!(((Boxed_short_::twice(2_i16,) as i32) == (4)));
    let mut oi: Outer_int_ = Outer_int_ { v: 3 };
    assert!(((Outer_int__Inner_int_::sum(&Outer_int_::with(&raw const oi, 4,),)) == (7)));
    let mut ol: Outer_long_ = Outer_long_ { v: 5_i64 };
    let mut ic: Outer_long__Inner_char_ = Outer_long__Inner_char_ {
        t: 6_i64,
        u: ('a' as libc::c_char),
    };
    assert!(((Outer_long__Inner_int_::sum(&Outer_long_::with(&raw const ol, 2,),)) == (7)));
    assert!(
        ((Outer_long__Inner_char_::sum(&raw const ic,)) == ((6) + (('a' as libc::c_char) as i32)))
    );
    assert!(((Boxed_int_::twice(3,)) == (6)));
    let mut bi: Boxed_int_ = Boxed_int_ { value: 4 };
    assert!(((Boxed_int_::plus(&raw const bi, 5,)) == (9)));
    assert!(((Boxed_long_::twice(10_i64,)) == (20_i64)));
    let mut bl: Boxed_long_ = Boxed_long_ { value: 7_i64 };
    assert!(((Boxed_long_::plus(&raw const bl, 1_i64,)) == (8_i64)));
    let mut imc: MyContainer_int_ = <MyContainer_int_>::default();
    assert!(MyContainer_int_::empty(&raw const imc,));
    MyContainer_int_::push_back(&raw mut imc, &mut 1);
    assert!(
        ((MyContainer_int_::size(&raw const imc,)) == (1_usize))
            && ((*MyContainer_int_::back_4(&raw mut imc,)) == (1))
    );
    MyContainer_int_::pop_back(&raw mut imc);
    assert!(MyContainer_int_::empty(&raw const imc,));
    let mut cmc: MyContainer_char_ = <MyContainer_char_>::default();
    assert!(MyContainer_char_::empty(&raw const cmc,));
    MyContainer_char_::push_back(&raw mut cmc, &mut ('a' as libc::c_char));
    assert!(
        ((MyContainer_char_::size(&raw const cmc,)) == (1_usize))
            && (((*MyContainer_char_::back_4(&raw mut cmc,)) as i32)
                == (('a' as libc::c_char) as i32))
    );
    MyContainer_char_::pop_back(&raw mut cmc);
    assert!(MyContainer_char_::empty(&raw const cmc,));
    let mut fmc: MyContainer_float_ = <MyContainer_float_>::default();
    assert!(MyContainer_float_::empty(&raw const fmc,));
    MyContainer_float_::push_back(&raw mut fmc, &mut (1_f64 as f32));
    assert!(
        ((MyContainer_float_::size(&raw const fmc,)) == (1_usize))
            && (((*MyContainer_float_::back_4(&raw mut fmc,)) as f64) == (1_f64))
    );
    MyContainer_float_::pop_back(&raw mut fmc);
    assert!(MyContainer_float_::empty(&raw const fmc,));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
