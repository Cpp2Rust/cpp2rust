extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    CopyAssignable,
    Default,
)]
#[byte_size(24)]
pub struct MyContainer_int_ {
    #[offset(0)]
    #[byte_size(24)]
    vec_: Vec<i32>,
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    CopyAssignable,
    Default,
)]
#[byte_size(24)]
pub struct MyContainer_char_ {
    #[offset(0)]
    #[byte_size(24)]
    vec_: Vec<i8>,
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    CopyAssignable,
    Default,
)]
#[byte_size(24)]
pub struct MyContainer_float_ {
    #[offset(0)]
    #[byte_size(24)]
    vec_: Vec<f32>,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(2)]
pub struct Boxed_short_ {
    #[offset(0)]
    pub value: i16,
}
impl Boxed_short_ {
    pub fn twice(mut v: i16) -> i16 {
        return (((v as i32) + (v as i32)) as i16);
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(4)]
pub struct Boxed_int_ {
    #[offset(0)]
    pub value: i32,
}
impl Boxed_int_ {
    pub fn twice(mut v: i32) -> i32 {
        return (v + v);
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(8)]
pub struct Boxed_long_ {
    #[offset(0)]
    pub value: i64,
}
impl Boxed_long_ {
    pub fn twice(mut v: i64) -> i64 {
        return (v + v);
    }
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(8)]
pub struct Outer_int__Inner_int_ {
    #[offset(0)]
    pub t: i32,
    #[offset(4)]
    pub u: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(4)]
pub struct Outer_int_ {
    #[offset(0)]
    pub v: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(16)]
pub struct Outer_long__Inner_int_ {
    #[offset(0)]
    pub t: i64,
    #[offset(8)]
    pub u: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(16)]
pub struct Outer_long__Inner_char_ {
    #[offset(0)]
    pub t: i64,
    #[offset(8)]
    pub u: i8,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(8)]
pub struct Outer_long_ {
    #[offset(0)]
    pub v: i64,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(4)]
pub struct Elem {
    #[offset(0)]
    pub i: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut ev: Vec<Elem> = Vec::new();
    {
        let __a1 = (Elem { i: 2 });
        ev.push(__a1)
    };
    assert!((ev[0_usize].i == 2));
    assert!(((({ Boxed_short_::twice(2_i16,) }) as i32) == 4));
    let oi: Value<Outer_int_> = Rc::new(RefCell::new(Outer_int_ { v: 3 }));
    assert!(
        (({
            Outer_int__Inner_int_Impl::sum(
                &Rc::new(RefCell::new(
                    ({ Outer_int_Impl::with(&oi.as_pointer(), 4) }),
                ))
                .as_pointer(),
            )
        }) == 7)
    );
    let ol: Value<Outer_long_> = Rc::new(RefCell::new(Outer_long_ { v: 5_i64 }));
    let ic: Value<Outer_long__Inner_char_> = Rc::new(RefCell::new(Outer_long__Inner_char_ {
        t: 6_i64,
        u: ('a' as i8),
    }));
    assert!(
        (({
            Outer_long__Inner_int_Impl::sum(
                &Rc::new(RefCell::new(
                    ({ Outer_long_Impl::with(&ol.as_pointer(), 2) }),
                ))
                .as_pointer(),
            )
        }) == 7)
    );
    assert!(
        (({ Outer_long__Inner_char_Impl::sum(&ic.as_pointer(),) }) == (6 + (('a' as i8) as i32)))
    );
    assert!((({ Boxed_int_::twice(3,) }) == 6));
    let bi: Value<Boxed_int_> = Rc::new(RefCell::new(Boxed_int_ { value: 4 }));
    assert!((({ Boxed_int_Impl::plus(&bi.as_pointer(), 5,) }) == 9));
    assert!((({ Boxed_long_::twice(10_i64,) }) == 20_i64));
    let bl: Value<Boxed_long_> = Rc::new(RefCell::new(Boxed_long_ { value: 7_i64 }));
    assert!((({ Boxed_long_Impl::plus(&bl.as_pointer(), 1_i64,) }) == 8_i64));
    let imc: Value<MyContainer_int_> = Rc::new(RefCell::new(<MyContainer_int_>::default()));
    assert!(({ MyContainer_int_Impl::empty(&imc.as_pointer(),) }));
    ({
        let _item: Value<i32> = Rc::new(RefCell::new(1));
        MyContainer_int_Impl::push_back(&imc.as_pointer(), _item.as_pointer())
    });
    assert!(
        (({ MyContainer_int_Impl::size(&imc.as_pointer(),) }) == 1_usize)
            && ((({ MyContainer_int_Impl::back_4(&imc.as_pointer(),) }).read()) == 1)
    );
    ({ MyContainer_int_Impl::pop_back(&imc.as_pointer()) });
    assert!(({ MyContainer_int_Impl::empty(&imc.as_pointer(),) }));
    let cmc: Value<MyContainer_char_> = Rc::new(RefCell::new(<MyContainer_char_>::default()));
    assert!(({ MyContainer_char_Impl::empty(&cmc.as_pointer(),) }));
    ({
        let _item: Value<i8> = Rc::new(RefCell::new(('a' as i8)));
        MyContainer_char_Impl::push_back(&cmc.as_pointer(), _item.as_pointer())
    });
    assert!(
        (({ MyContainer_char_Impl::size(&cmc.as_pointer(),) }) == 1_usize)
            && (((({ MyContainer_char_Impl::back_4(&cmc.as_pointer(),) }).read()) as i32)
                == (('a' as i8) as i32))
    );
    ({ MyContainer_char_Impl::pop_back(&cmc.as_pointer()) });
    assert!(({ MyContainer_char_Impl::empty(&cmc.as_pointer(),) }));
    let fmc: Value<MyContainer_float_> = Rc::new(RefCell::new(<MyContainer_float_>::default()));
    assert!(({ MyContainer_float_Impl::empty(&fmc.as_pointer(),) }));
    ({
        let _item: Value<f32> = Rc::new(RefCell::new((1_f64 as f32)));
        MyContainer_float_Impl::push_back(&fmc.as_pointer(), _item.as_pointer())
    });
    assert!(
        (({ MyContainer_float_Impl::size(&fmc.as_pointer(),) }) == 1_usize)
            && (((({ MyContainer_float_Impl::back_4(&fmc.as_pointer(),) }).read()) as f64)
                == 1_f64)
    );
    ({ MyContainer_float_Impl::pop_back(&fmc.as_pointer()) });
    assert!(({ MyContainer_float_Impl::empty(&fmc.as_pointer(),) }));
    return 0;
}
pub trait Boxed_int_Impl {
    fn plus(&self, other: i32) -> i32;
}
impl Boxed_int_Impl for Ptr<Boxed_int_> {
    fn plus(&self, mut other: i32) -> i32 {
        return ((*self).with(|__s| __s.value) + other);
    }
}
pub trait Boxed_long_Impl {
    fn plus(&self, other: i64) -> i64;
}
impl Boxed_long_Impl for Ptr<Boxed_long_> {
    fn plus(&self, mut other: i64) -> i64 {
        return ((*self).with(|__s| __s.value) + other);
    }
}
pub trait Boxed_short_Impl {
    fn plus(&self, other: i16) -> i16;
}
impl Boxed_short_Impl for Ptr<Boxed_short_> {
    fn plus(&self, mut other: i16) -> i16 {
        return ((((*self).with(|__s| __s.value) as i32) + (other as i32)) as i16);
    }
}
pub trait MyContainer_char_Impl {
    fn empty(&self) -> bool;
    fn size(&self) -> usize;
    fn back_3(&self) -> Ptr<i8> {
        unimplemented!()
    }
    fn back_4(&self) -> Ptr<i8>;
    fn pop_back(&self);
    fn push_back(&self, item: Ptr<i8>);
}
impl MyContainer_char_Impl for Ptr<MyContainer_char_> {
    fn empty(&self) -> bool {
        return (*(*self).upgrade().deref()).vec_.is_empty();
    }
    fn size(&self) -> usize {
        return (*(*self).upgrade().deref()).vec_.len();
    }
    fn back_4(&self) -> Ptr<i8> {
        return {
            let __n = (*(*self).upgrade().deref()).vec_.len() - 1;
            field_ref!((*self), vec_).decay().offset((__n) as isize)
        };
    }
    fn pop_back(&self) {
        field!((*self), vec_).with_mut(|__v: &mut Vec<i8>| __v.pop());
        return;
    }
    fn push_back(&self, item: Ptr<i8>) {
        {
            let a0_clone = (item.read()).clone();
            field!((*self), vec_).with_mut(|__v: &mut Vec<i8>| __v.push(a0_clone))
        };
    }
}
impl MoveAssignable for MyContainer_char_ {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<MyContainer_char_>) -> Ptr<MyContainer_char_> {
        field!((*this), vec_).with_mut(|__b0| {
            (*__b0) = field!(_a0, vec_).with_mut(std::mem::take);
        });
        return (*this).clone();
    }
}
impl MoveConstructible for MyContainer_char_ {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<MyContainer_char_>) {
        field!((*this), vec_).write(field!(_a0, vec_).with_mut(std::mem::take));
    }
}
pub trait MyContainer_float_Impl {
    fn empty(&self) -> bool;
    fn size(&self) -> usize;
    fn back_3(&self) -> Ptr<f32> {
        unimplemented!()
    }
    fn back_4(&self) -> Ptr<f32>;
    fn pop_back(&self);
    fn push_back(&self, item: Ptr<f32>);
}
impl MyContainer_float_Impl for Ptr<MyContainer_float_> {
    fn empty(&self) -> bool {
        return (*(*self).upgrade().deref()).vec_.is_empty();
    }
    fn size(&self) -> usize {
        return (*(*self).upgrade().deref()).vec_.len();
    }
    fn back_4(&self) -> Ptr<f32> {
        return {
            let __n = (*(*self).upgrade().deref()).vec_.len() - 1;
            field_ref!((*self), vec_).decay().offset((__n) as isize)
        };
    }
    fn pop_back(&self) {
        field!((*self), vec_).with_mut(|__v: &mut Vec<f32>| __v.pop());
        return;
    }
    fn push_back(&self, item: Ptr<f32>) {
        {
            let a0_clone = (item.read()).clone();
            field!((*self), vec_).with_mut(|__v: &mut Vec<f32>| __v.push(a0_clone))
        };
    }
}
impl MoveAssignable for MyContainer_float_ {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<MyContainer_float_>) -> Ptr<MyContainer_float_> {
        field!((*this), vec_).with_mut(|__b0| {
            (*__b0) = field!(_a0, vec_).with_mut(std::mem::take);
        });
        return (*this).clone();
    }
}
impl MoveConstructible for MyContainer_float_ {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<MyContainer_float_>) {
        field!((*this), vec_).write(field!(_a0, vec_).with_mut(std::mem::take));
    }
}
pub trait MyContainer_int_Impl {
    fn empty(&self) -> bool;
    fn size(&self) -> usize;
    fn back_3(&self) -> Ptr<i32> {
        unimplemented!()
    }
    fn back_4(&self) -> Ptr<i32>;
    fn pop_back(&self);
    fn push_back(&self, item: Ptr<i32>);
}
impl MyContainer_int_Impl for Ptr<MyContainer_int_> {
    fn empty(&self) -> bool {
        return (*(*self).upgrade().deref()).vec_.is_empty();
    }
    fn size(&self) -> usize {
        return (*(*self).upgrade().deref()).vec_.len();
    }
    fn back_4(&self) -> Ptr<i32> {
        return {
            let __n = (*(*self).upgrade().deref()).vec_.len() - 1;
            field_ref!((*self), vec_).decay().offset((__n) as isize)
        };
    }
    fn pop_back(&self) {
        field!((*self), vec_).with_mut(|__v: &mut Vec<i32>| __v.pop());
        return;
    }
    fn push_back(&self, item: Ptr<i32>) {
        {
            let a0_clone = (item.read()).clone();
            field!((*self), vec_).with_mut(|__v: &mut Vec<i32>| __v.push(a0_clone))
        };
    }
}
impl MoveAssignable for MyContainer_int_ {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<MyContainer_int_>) -> Ptr<MyContainer_int_> {
        field!((*this), vec_).with_mut(|__b0| {
            (*__b0) = field!(_a0, vec_).with_mut(std::mem::take);
        });
        return (*this).clone();
    }
}
impl MoveConstructible for MyContainer_int_ {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<MyContainer_int_>) {
        field!((*this), vec_).write(field!(_a0, vec_).with_mut(std::mem::take));
    }
}
pub trait Outer_int_Impl {
    fn with(&self, n: i32) -> Outer_int__Inner_int_;
}
impl Outer_int_Impl for Ptr<Outer_int_> {
    fn with(&self, mut n: i32) -> Outer_int__Inner_int_ {
        return Outer_int__Inner_int_ {
            t: (*self).with(|__s| __s.v),
            u: n,
        };
    }
}
pub trait Outer_int__Inner_int_Impl {
    fn sum(&self) -> i32;
}
impl Outer_int__Inner_int_Impl for Ptr<Outer_int__Inner_int_> {
    fn sum(&self) -> i32 {
        return (((*self).with(|__s| __s.t) as i32) + ((*self).with(|__s| __s.u) as i32));
    }
}
pub trait Outer_long_Impl {
    fn with(&self, n: i32) -> Outer_long__Inner_int_;
}
impl Outer_long_Impl for Ptr<Outer_long_> {
    fn with(&self, mut n: i32) -> Outer_long__Inner_int_ {
        return Outer_long__Inner_int_ {
            t: (*self).with(|__s| __s.v),
            u: n,
        };
    }
}
pub trait Outer_long__Inner_char_Impl {
    fn sum(&self) -> i32;
}
impl Outer_long__Inner_char_Impl for Ptr<Outer_long__Inner_char_> {
    fn sum(&self) -> i32 {
        return (((*self).with(|__s| __s.t) as i32) + ((*self).with(|__s| __s.u) as i32));
    }
}
pub trait Outer_long__Inner_int_Impl {
    fn sum(&self) -> i32;
}
impl Outer_long__Inner_int_Impl for Ptr<Outer_long__Inner_int_> {
    fn sum(&self) -> i32 {
        return (((*self).with(|__s| __s.t) as i32) + ((*self).with(|__s| __s.u) as i32));
    }
}
pub fn __cpp2rust_init_globals() {}
