extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Record,
    ByteRepr,
    ZeroInitialization,
    FnPtrArg,
    CppFrom,
    DefaultInitializable,
    Memberwise,
    Swappable,
)]
#[memberwise(move_constructor, move_assign)]
#[cpp_from(i32, construct, value)]
#[byte_size(32)]
pub struct S {
    #[offset(0)]
    #[byte_size(24)]
    pub v: Vec<i32>,
    #[offset(24)]
    #[byte_size(8)]
    #[array_len(2)]
    pub n: Box<[i32]>,
}
impl Default for S {
    fn default() -> Self {
        { <S>::zero_init() }
    }
}
#[derive(
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    Destructible,
    Memberwise,
    CopyConstructible,
    Swappable,
    Default,
)]
#[memberwise(move_constructor, copy_assign, move_assign)]
#[byte_size(24)]
pub struct T {
    #[offset(0)]
    #[byte_size(24)]
    pub v: Vec<i32>,
}
impl ConstructibleFrom<()> for T {
    fn constructor(this: &Ptr<Self>, (): ()) {
        field!((*this), v).write(Vec::new());
    }
}
impl DefaultConstructible for T {}
pub fn sum_0(s: Ptr<S>) -> i32 {
    return ({
        ({ (((*s.upgrade().deref()).v.len()) as i32) } + { (array_elem!(s, n, 0).read()) })
    } + { (array_elem!(s, n, 1).read()) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S(2));
    assert!((({ sum_0(s.as_pointer(),) }) == 7));
    assert!((({ shuffle_1(3,) }) == 10));
    let t: Value<T> = Rc::new(RefCell::new(T {
        v: Vec::from([1, 2]),
    }));
    assert!((({ TImpl::size(&t.as_pointer(),) }) == 2));
    return 0;
}
pub fn shuffle_1(mut x: i32) -> i32 {
    object!(a, S(x));
    object!(b, S, RvalueRef::bind(a.as_pointer()));
    assert!(({ (*a.borrow()).v.is_empty() }));
    object!(c, S(1));
    assign!(c = RvalueRef(b));
    assert!(({ (*b.borrow()).v.is_empty() }));
    let t: Value<T> = Rc::new(RefCell::new(T { v: Vec::from([1]) }));
    object!(u, T, RvalueRef::bind(t.as_pointer()));
    object!(w, T);
    assign!(w = RvalueRef(u));
    assert!(
        ((({ TImpl::size(&t.as_pointer(),) }) == 0) && (({ TImpl::size(&u.as_pointer(),) }) == 0))
            && (({ TImpl::size(&w.as_pointer(),) }) == 1)
    );
    return ({ sum_0(c.as_pointer()) });
}
pub trait SImpl {
    fn construct(&self, x: i32);
}
impl SImpl for Ptr<S> {
    fn construct(&self, x: i32) {
        let x: Value<i32> = Rc::new(RefCell::new(x));
        field!((*self), v).write(
            (0..({ ((*x.borrow()) as usize) }))
                .map(|_| copy_constructed(x.as_pointer().clone()))
                .collect(),
        );
        field!((*self), n).write(Box::new([(*x.borrow()), ((*x.borrow()) + 1)]));
    }
}
pub trait TImpl {
    fn size(&self) -> i32;
}
impl TImpl for Ptr<T> {
    fn size(&self) -> i32 {
        return (((*(*self).upgrade().deref()).v.len()) as i32);
    }
}
pub fn __cpp2rust_init_globals() {}
