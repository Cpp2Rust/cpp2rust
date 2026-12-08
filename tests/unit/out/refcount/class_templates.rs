extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct MyContainer_int_ {
    #[offset(0)]
    #[byte_size(24)]
    vec_: CxxVector<i32>,
}
impl MyContainer_int_ {
    pub fn empty(this: Ptr<Self>) -> bool {
        return CxxVector::empty((field_ptr!(this, vec_)).bind_lvalue_const());
    }
    pub fn size(this: Ptr<Self>) -> usize {
        return CxxVector::size((field_ptr!(this, vec_)).bind_lvalue_const());
    }
    pub fn back_4(this: Ptr<Self>) -> Ptr<i32> {
        return CxxVector::back((field_ptr!(this, vec_)).bind_lvalue());
    }
    pub fn pop_back(this: Ptr<Self>) {
        CxxVector::pop_back((field_ptr!(this, vec_)).bind_lvalue());
        return;
    }
    pub fn push_back(this: Ptr<Self>, item: Ptr<i32>) {
        CxxVector::push_back(
            (field_ptr!(this, vec_)).bind_lvalue(),
            ((item).clone()).bind_lvalue_const(),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, vec_)));
    }
}
impl IsNothrowMoveConstructible for MyContainer_int_ {
    type Type = TrueType;
}
impl IsCopyConstructible for MyContainer_int_ {
    type Type = TrueType;
}
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct MyContainer_char_ {
    #[offset(0)]
    #[byte_size(24)]
    vec_: CxxVector<i8>,
}
impl MyContainer_char_ {
    pub fn empty(this: Ptr<Self>) -> bool {
        return CxxVector::empty((field_ptr!(this, vec_)).bind_lvalue_const());
    }
    pub fn size(this: Ptr<Self>) -> usize {
        return CxxVector::size((field_ptr!(this, vec_)).bind_lvalue_const());
    }
    pub fn back_4(this: Ptr<Self>) -> Ptr<i8> {
        return CxxVector::back((field_ptr!(this, vec_)).bind_lvalue());
    }
    pub fn pop_back(this: Ptr<Self>) {
        CxxVector::pop_back((field_ptr!(this, vec_)).bind_lvalue());
        return;
    }
    pub fn push_back(this: Ptr<Self>, item: Ptr<i8>) {
        CxxVector::push_back(
            (field_ptr!(this, vec_)).bind_lvalue(),
            ((item).clone()).bind_lvalue_const(),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, vec_)));
    }
}
impl IsNothrowMoveConstructible for MyContainer_char_ {
    type Type = TrueType;
}
impl IsCopyConstructible for MyContainer_char_ {
    type Type = TrueType;
}
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise, CopyConstructible, Swappable)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[derive(Constructors)]
#[constructor(constructor_1)]
#[byte_size(24)]
pub struct MyContainer_float_ {
    #[offset(0)]
    #[byte_size(24)]
    vec_: CxxVector<f32>,
}
impl MyContainer_float_ {
    pub fn empty(this: Ptr<Self>) -> bool {
        return CxxVector::empty((field_ptr!(this, vec_)).bind_lvalue_const());
    }
    pub fn size(this: Ptr<Self>) -> usize {
        return CxxVector::size((field_ptr!(this, vec_)).bind_lvalue_const());
    }
    pub fn back_4(this: Ptr<Self>) -> Ptr<f32> {
        return CxxVector::back((field_ptr!(this, vec_)).bind_lvalue());
    }
    pub fn pop_back(this: Ptr<Self>) {
        CxxVector::pop_back((field_ptr!(this, vec_)).bind_lvalue());
        return;
    }
    pub fn push_back(this: Ptr<Self>, item: Ptr<f32>) {
        CxxVector::push_back(
            (field_ptr!(this, vec_)).bind_lvalue(),
            ((item).clone()).bind_lvalue_const(),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        DefaultConstructible::default_constructor((field_ptr!(this, vec_)));
    }
}
impl IsNothrowMoveConstructible for MyContainer_float_ {
    type Type = TrueType;
}
impl IsCopyConstructible for MyContainer_float_ {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(2)]
pub struct Boxed_short_ {
    #[offset(0)]
    pub value: i16,
}
impl Boxed_short_ {
    pub fn twice(mut v: i16) -> i16 {
        return (((v as i32) + (v as i32)) as i16);
    }
    pub fn plus(this: Ptr<Self>, mut other: i16) -> i16 {
        return (((this.with(|__s| __s.value) as i32) + (other as i32)) as i16);
    }
}
impl IsNothrowMoveConstructible for Boxed_short_ {
    type Type = TrueType;
}
impl IsCopyConstructible for Boxed_short_ {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Boxed_int_ {
    #[offset(0)]
    pub value: i32,
}
impl Boxed_int_ {
    pub fn twice(mut v: i32) -> i32 {
        return (v + v);
    }
    pub fn plus(this: Ptr<Self>, mut other: i32) -> i32 {
        return (this.with(|__s| __s.value) + other);
    }
}
impl IsNothrowMoveConstructible for Boxed_int_ {
    type Type = TrueType;
}
impl IsCopyConstructible for Boxed_int_ {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Boxed_long_ {
    #[offset(0)]
    pub value: i64,
}
impl Boxed_long_ {
    pub fn twice(mut v: i64) -> i64 {
        return (v + v);
    }
    pub fn plus(this: Ptr<Self>, mut other: i64) -> i64 {
        return (this.with(|__s| __s.value) + other);
    }
}
impl IsNothrowMoveConstructible for Boxed_long_ {
    type Type = TrueType;
}
impl IsCopyConstructible for Boxed_long_ {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Outer_int__Inner_int_ {
    #[offset(0)]
    pub t: i32,
    #[offset(4)]
    pub u: i32,
}
impl Outer_int__Inner_int_ {
    pub fn sum(this: Ptr<Self>) -> i32 {
        return ((this.with(|__s| __s.t) as i32) + (this.with(|__s| __s.u) as i32));
    }
}
impl IsNothrowMoveConstructible for Outer_int__Inner_int_ {
    type Type = TrueType;
}
impl IsCopyConstructible for Outer_int__Inner_int_ {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Outer_int_ {
    #[offset(0)]
    pub v: i32,
}
impl Outer_int_ {
    pub fn with(this: Ptr<Self>, mut n: i32) -> Outer_int__Inner_int_ {
        return Outer_int__Inner_int_ {
            t: this.with(|__s| __s.v),
            u: n,
        };
    }
}
impl IsNothrowMoveConstructible for Outer_int_ {
    type Type = TrueType;
}
impl IsCopyConstructible for Outer_int_ {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Outer_long__Inner_int_ {
    #[offset(0)]
    pub t: i64,
    #[offset(8)]
    pub u: i32,
}
impl Outer_long__Inner_int_ {
    pub fn sum(this: Ptr<Self>) -> i32 {
        return ((this.with(|__s| __s.t) as i32) + (this.with(|__s| __s.u) as i32));
    }
}
impl IsNothrowMoveConstructible for Outer_long__Inner_int_ {
    type Type = TrueType;
}
impl IsCopyConstructible for Outer_long__Inner_int_ {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Outer_long__Inner_char_ {
    #[offset(0)]
    pub t: i64,
    #[offset(8)]
    pub u: i8,
}
impl Outer_long__Inner_char_ {
    pub fn sum(this: Ptr<Self>) -> i32 {
        return ((this.with(|__s| __s.t) as i32) + (this.with(|__s| __s.u) as i32));
    }
}
impl IsNothrowMoveConstructible for Outer_long__Inner_char_ {
    type Type = TrueType;
}
impl IsCopyConstructible for Outer_long__Inner_char_ {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Outer_long_ {
    #[offset(0)]
    pub v: i64,
}
impl Outer_long_ {
    pub fn with(this: Ptr<Self>, mut n: i32) -> Outer_long__Inner_int_ {
        return Outer_long__Inner_int_ {
            t: this.with(|__s| __s.v),
            u: n,
        };
    }
}
impl IsNothrowMoveConstructible for Outer_long_ {
    type Type = TrueType;
}
impl IsCopyConstructible for Outer_long_ {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Elem {
    #[offset(0)]
    pub i: i32,
}
impl IsNothrowMoveConstructible for Elem {
    type Type = TrueType;
}
impl IsCopyConstructible for Elem {
    type Type = TrueType;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(ev, CxxVector<Elem>, |ev| {
        DefaultConstructible::default_constructor((ev.clone()))
    });
    ({
        let __tmp_0: Value<Elem> = Rc::new(RefCell::new(Elem { i: 2 }));
        CxxVector::push_back_rvalue(
            (ev.as_pointer()).bind_lvalue(),
            (__tmp_0.as_pointer()).bind_rvalue(),
        )
    });
    assert!((CxxVector::element((ev.as_pointer()).bind_lvalue(), 0_usize).with(|__s| __s.i) == 2));
    assert!(((({ Boxed_short_::twice(2_i16,) }) as i32) == 4));
    let oi: Value<Outer_int_> = Rc::new(RefCell::new(Outer_int_ { v: 3 }));
    assert!(
        (({
            Outer_int__Inner_int_::sum(
                Rc::new(RefCell::new(({ Outer_int_::with(oi.as_pointer(), 4) }))).as_pointer(),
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
            Outer_long__Inner_int_::sum(
                Rc::new(RefCell::new(({ Outer_long_::with(ol.as_pointer(), 2) }))).as_pointer(),
            )
        }) == 7)
    );
    assert!((({ Outer_long__Inner_char_::sum(ic.as_pointer(),) }) == (6 + (('a' as i8) as i32))));
    assert!((({ Boxed_int_::twice(3,) }) == 6));
    let bi: Value<Boxed_int_> = Rc::new(RefCell::new(Boxed_int_ { value: 4 }));
    assert!((({ Boxed_int_::plus(bi.as_pointer(), 5,) }) == 9));
    assert!((({ Boxed_long_::twice(10_i64,) }) == 20_i64));
    let bl: Value<Boxed_long_> = Rc::new(RefCell::new(Boxed_long_ { value: 7_i64 }));
    assert!((({ Boxed_long_::plus(bl.as_pointer(), 1_i64,) }) == 8_i64));
    object!(imc, MyContainer_int_::constructor_1());
    assert!(({ MyContainer_int_::empty(imc.as_pointer(),) }));
    ({
        let _item: Value<i32> = Rc::new(RefCell::new(1));
        MyContainer_int_::push_back(imc.as_pointer(), _item.as_pointer())
    });
    assert!(
        (({ MyContainer_int_::size(imc.as_pointer(),) }) == 1_usize)
            && ((({ MyContainer_int_::back_4(imc.as_pointer(),) }).read()) == 1)
    );
    ({ MyContainer_int_::pop_back(imc.as_pointer()) });
    assert!(({ MyContainer_int_::empty(imc.as_pointer(),) }));
    object!(cmc, MyContainer_char_::constructor_1());
    assert!(({ MyContainer_char_::empty(cmc.as_pointer(),) }));
    ({
        let _item: Value<i8> = Rc::new(RefCell::new(('a' as i8)));
        MyContainer_char_::push_back(cmc.as_pointer(), _item.as_pointer())
    });
    assert!(
        (({ MyContainer_char_::size(cmc.as_pointer(),) }) == 1_usize)
            && (((({ MyContainer_char_::back_4(cmc.as_pointer(),) }).read()) as i32)
                == (('a' as i8) as i32))
    );
    ({ MyContainer_char_::pop_back(cmc.as_pointer()) });
    assert!(({ MyContainer_char_::empty(cmc.as_pointer(),) }));
    object!(fmc, MyContainer_float_::constructor_1());
    assert!(({ MyContainer_float_::empty(fmc.as_pointer(),) }));
    ({
        let _item: Value<f32> = Rc::new(RefCell::new((1_f64 as f32)));
        MyContainer_float_::push_back(fmc.as_pointer(), _item.as_pointer())
    });
    assert!(
        (({ MyContainer_float_::size(fmc.as_pointer(),) }) == 1_usize)
            && (((({ MyContainer_float_::back_4(fmc.as_pointer(),) }).read()) as f64) == 1_f64)
    );
    ({ MyContainer_float_::pop_back(fmc.as_pointer()) });
    assert!(({ MyContainer_float_::empty(fmc.as_pointer(),) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
