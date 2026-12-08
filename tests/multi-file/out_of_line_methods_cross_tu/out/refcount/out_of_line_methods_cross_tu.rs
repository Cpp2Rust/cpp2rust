extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, DefaultConstructible, Memberwise, CopyConstructible, Movable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn get(this: Ptr<Self>) -> i32 {
        return this.with(|__s| __s.v);
    }
}
impl IsNothrowMoveConstructible for S {
    type Type = TrueType;
}
impl IsCopyConstructible for S {
    type Type = TrueType;
}
#[derive(CppRecord, DefaultInitializable)]
#[byte_size(4)]
pub struct M {
    #[offset(0)]
    pub v: i32,
}
impl M {}
impl IsNothrowMoveConstructible for M {
    type Type = FalseType;
}
impl IsCopyConstructible for M {
    type Type = TrueType;
}
#[derive(Clone, CppRecord, VaArg, Memberwise, CopyConstructible, Movable)]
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
impl IsNothrowMoveConstructible for D {
    type Type = TrueType;
}
impl IsCopyConstructible for D {
    type Type = TrueType;
}
pub trait Base {
    fn apply(&mut self, x: i32) -> i32;
}
#[derive(Copy, Clone, CppRecord, VaArg, DefaultInitializable, Copyable)]
#[byte_size(16)]
pub struct Derived {
    #[offset(8)]
    pub factor: i32,
}
impl Derived {}
impl IsNothrowMoveConstructible for Derived {
    type Type = TrueType;
}
impl IsCopyConstructible for Derived {
    type Type = TrueType;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl IsNothrowMoveConstructible for Pair {
    type Type = TrueType;
}
impl IsCopyConstructible for Pair {
    type Type = TrueType;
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
    assert!((({ S::get(s.as_pointer(),) }) == 1));
    ({ S::set(s.as_pointer(), 4) });
    assert!((({ S::get(s.as_pointer(),) }) == 4));
    assert!((({ S::add(s.as_pointer(), 2,) }) == 6));
    object!(m, M::constructor_1(2));
    object!(n, M::constructor_2(RvalueRef::bind(m.as_pointer())));
    assert!(({ (*n.borrow()).v } == 2));
    object!(c, M::constructor_3(LvalueRef::bind(n.as_pointer())));
    assert!(({ (*c.borrow()).v } == 3));
    assert!((({ move_m_1(5,) }) == 5));
    object!(d, D::constructor_1());
    assert!(({ (*d.borrow()).n } == 0) && (({ (*d.borrow()).p.clone() }).is_null()));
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
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, v).write(x);
    }
}
impl M {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, v).write(x);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<M>) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<M>>) {
        let o = o.as_pointer();
        field!(this, v).write((o.with(|__s| __s.v) + 1));
    }
}
impl D {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, n).write(0);
        field!(this, p).write(Ptr::<i32>::null());
    }
}
impl Derived {
    pub fn constructor_1(this: Ptr<Self>, mut factor: i32) {
        field!(this, factor).write(factor);
    }
}
impl S {}
impl Destructible for S {
    fn destroy(this: Ptr<Self>) {}
}
impl S {
    pub fn set(this: Ptr<Self>, mut x: i32) {
        field!(this, v).write(x);
    }
}
impl S {
    pub fn add(this: Ptr<Self>, mut x: i32) -> i32 {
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
    fn destroy(this: Ptr<Self>) {}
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
impl Constructor<()> for D {
    fn constructor(this: Ptr<Self>, _: ()) {
        unreachable!("D::default_constructor is never defined")
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for M {
    fn constructor(this: Ptr<Self>, _: (LvalueRef<Const<Self>>,)) {
        unreachable!("M::copy_constructor is never defined")
    }
}
impl Constructor<(RvalueRef<Self>,)> for M {
    fn constructor(this: Ptr<Self>, _: (RvalueRef<Self>,)) {
        unreachable!("M::move_constructor is never defined")
    }
}
impl Base for Derived {
    fn apply(&mut self, mut x: i32) -> i32 {
        return ({ self.factor } * x);
    }
}
pub fn __cpp2rust_init_globals() {}
