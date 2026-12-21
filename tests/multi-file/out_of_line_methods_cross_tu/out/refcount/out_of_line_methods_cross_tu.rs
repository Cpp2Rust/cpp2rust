#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn get(self: LvalueRef<Const<Self>>) -> i32 {
        let this = self.as_pointer();
        return this.with(|__s| __s.v);
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct M {
    #[offset(0)]
    pub v: i32,
}
impl M {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct D {
    #[offset(0)]
    pub n: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl D {}
pub trait Base {
    fn apply(&mut self, x: i32) -> i32;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(16)]
pub struct Derived {
    #[offset(8)]
    pub factor: i32,
}
impl Derived {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
pub fn pair_diff_0(mut p: Ptr<Pair>) -> i32 {
    return ({ p.with(|__s| __s.first) } - { p.with(|__s| __s.second) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S::constructor_1(1));
    assert!((({ s.as_pointer().bind_lvalue_const().get() }) == 1));
    ({ s.as_pointer().bind_lvalue().set(4) });
    assert!((({ s.as_pointer().bind_lvalue_const().get() }) == 4));
    assert!((({ s.as_pointer().bind_lvalue().add(2,) }) == 6));
    object!(m, M::constructor_1(2));
    object!(n, M::constructor_2(RvalueRef::bind(m.as_pointer())));
    assert!(({ (*n.borrow()).v } == 2));
    object!(c, M::constructor_3(LvalueRef::bind(n.as_pointer())));
    assert!(({ (*c.borrow()).v } == 3));
    assert!((({ move_m_1(5,) }) == 5));
    object!(d, D::constructor_1());
    assert!((({ (*d.borrow()).n } == 0) && (({ (*d.borrow()).p.clone() }).is_null())));
    object!(derived, Derived::constructor_1(3));
    let mut base: PtrDyn<dyn Base> = (derived.as_pointer()).to_dyn::<dyn Base>(|w| w);
    assert!((({ (*base.upgrade().deref_mut()).apply(5,) }) == 15));
    let pair: Value<Pair> = Rc::new(RefCell::new(Pair {
        first: 7,
        second: 3,
    }));
    assert!((({ pair_sum_2((pair.as_pointer()),) }) == 10));
    assert!((({ pair_diff_0((pair.as_pointer()),) }) == 4));
    return 0;
}
impl S {
    pub fn constructor_1(self: Ptr<Self>, mut x: i32) {
        field!(self, v).write(x);
    }
}
impl M {
    pub fn constructor_1(self: Ptr<Self>, mut x: i32) {
        field!(self, v).write(x);
    }
    pub fn constructor_2(self: Ptr<Self>, _a0: RvalueRef<M>) {
        let _a0 = _a0.as_pointer();
        field!(self, v).write({ (*_a0.upgrade().deref()).v });
    }
    pub fn constructor_3(self: Ptr<Self>, o: LvalueRef<Const<M>>) {
        let o = o.as_pointer();
        field!(self, v).write((o.with(|__s| __s.v) + 1));
    }
}
impl D {
    pub fn constructor_1(self: Ptr<Self>) {
        field!(self, n).write(0);
        field!(self, p).write(Ptr::<i32>::null());
    }
}
impl Derived {
    pub fn constructor_1(self: Ptr<Self>, mut factor: i32) {
        field!(self, factor).write(factor);
    }
}
impl S {}
impl Destructible for S {
    fn destroy(self: LvalueRef<Self>) {
        let this = self.as_pointer();
    }
}
impl S {
    pub fn set(self: LvalueRef<Self>, mut x: i32) {
        let this = self.as_pointer();
        field!(this, v).write(x);
    }
}
impl S {
    pub fn add(self: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = self.as_pointer();
        {
            field!(this, v).with_mut(|__v| *__v = *__v + x)
        };
        return this.with(|__s| __s.v);
    }
}
impl M {}
impl M {}
impl M {}
impl D {}
impl Destructible for D {
    fn destroy(self: LvalueRef<Self>) {
        let this = self.as_pointer();
    }
}
pub fn move_m_1(mut x: i32) -> i32 {
    object!(m, M::constructor_1(x));
    object!(n, M::constructor_2(RvalueRef::bind(m.as_pointer())));
    return { (*n.borrow()).v };
}
impl Derived {}
pub fn pair_sum_2(mut p: Ptr<Pair>) -> i32 {
    return ({ p.with(|__s| __s.first) } + { p.with(|__s| __s.second) });
}
impl Base for Derived {
    fn apply(&mut self, mut x: i32) -> i32 {
        return ({ self.factor } * x);
    }
}
pub fn __cpp2rust_init_globals() {}
