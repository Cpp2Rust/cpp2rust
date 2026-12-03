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
    DefaultConstructible,
    Memberwise,
    CopyConstructible,
    Movable,
)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default)]
#[byte_size(4)]
pub struct M {
    #[offset(0)]
    pub v: i32,
}
pub trait Base {
    fn apply(&mut self, x: i32) -> i32;
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    DefaultInitializable,
    Copyable,
    Default,
)]
#[byte_size(16)]
pub struct Derived {
    #[offset(8)]
    pub factor: i32,
}
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
)]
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
    object!(s, S(1));
    assert!((({ SImpl::get(&s.as_pointer(),) }) == 1));
    ({ SImpl::set(&s.as_pointer(), 4) });
    assert!((({ SImpl::get(&s.as_pointer(),) }) == 4));
    assert!((({ SImpl::add(&s.as_pointer(), 2,) }) == 6));
    object!(m, M(2));
    object!(n, M, RvalueRef::bind(m.as_pointer()));
    assert!(({ (*n.borrow()).v } == 2));
    object!(c, M, LvalueRef::bind(n.as_pointer()));
    assert!(({ (*c.borrow()).v } == 3));
    assert!((({ move_m_1(5,) }) == 5));
    object!(derived, Derived(3));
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
impl ConstructibleFrom<(RvalueRef<Self>,)> for M {
    fn constructor(this: &Ptr<Self>, (_a0,): (RvalueRef<M>,)) {
        let _a0 = _a0.as_pointer();
        field!((*this), v).write({ (*_a0.upgrade().deref()).v });
    }
}
impl MoveConstructible for M {}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for M {
    fn constructor(this: &Ptr<Self>, (o,): (LvalueRef<Const<M>>,)) {
        let o = o.as_pointer();
        field!((*this), v).write((o.with(|__s| __s.v) + 1));
    }
}
impl CopyConstructible for M {}
impl S {}
impl Destructible for S {
    fn destroy(this: &Ptr<Self>) {}
}
impl M {}
pub fn move_m_1(mut x: i32) -> i32 {
    object!(m, M(x));
    object!(n, M, RvalueRef::bind(m.as_pointer()));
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
pub trait DerivedImpl {
    fn construct(&self, mut factor: i32) {
        unimplemented!()
    }
}
impl DerivedImpl for Ptr<Derived> {
    fn construct(&self, mut factor: i32) {
        field!((*self), factor).write(factor);
    }
}
pub trait MImpl {
    fn construct(&self, mut x: i32) {
        unimplemented!()
    }
}
impl MImpl for Ptr<M> {
    fn construct(&self, mut x: i32) {
        field!((*self), v).write(x);
    }
}
pub trait SImpl {
    fn construct(&self, mut x: i32) {
        unimplemented!()
    }
    fn get(&self) -> i32;
    fn set(&self, mut x: i32) {
        unimplemented!()
    }
    fn add(&self, mut x: i32) -> i32 {
        unimplemented!()
    }
}
impl SImpl for Ptr<S> {
    fn get(&self) -> i32 {
        return (*self).with(|__s| __s.v);
    }
    fn construct(&self, mut x: i32) {
        field!((*self), v).write(x);
    }
    fn set(&self, mut x: i32) {
        field!((*self), v).write(x);
    }
    fn add(&self, mut x: i32) -> i32 {
        {
            field!((*self), v).with_mut(|__v| *__v = *__v + x)
        };
        return (*self).with(|__s| __s.v);
    }
}
pub fn __cpp2rust_init_globals() {}
