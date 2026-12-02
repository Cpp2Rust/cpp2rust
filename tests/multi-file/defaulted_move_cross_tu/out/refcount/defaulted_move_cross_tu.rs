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
    Destructible,
    DefaultConstructible,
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
impl DefaultConstructible for T {
    fn default_constructor(this: &Ptr<Self>) {
        {
            TImpl::construct_1(this);
        }
    }
}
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
    let s: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
    SImpl::construct(&s.as_pointer(), { 2 });
    assert!((({ sum_0(s.as_pointer(),) }) == 7));
    assert!((({ shuffle_1(3,) }) == 10));
    let t: Value<T> = Rc::new(RefCell::new(T {
        v: Vec::from([1, 2]),
    }));
    assert!((({ TImpl::size(&t.as_pointer(),) }) == 2));
    return 0;
}
pub fn shuffle_1(mut x: i32) -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
    SImpl::construct(&a.as_pointer(), { x });
    let b: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
    MoveConstructible::move_constructor(&b.as_pointer(), { a.as_pointer() });
    assert!(({ (*a.borrow()).v.is_empty() }));
    let c: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
    SImpl::construct(&c.as_pointer(), { 1 });
    ({ MoveAssignable::move_assign(&c.as_pointer(), b.as_pointer()) });
    assert!(({ (*b.borrow()).v.is_empty() }));
    let t: Value<T> = Rc::new(RefCell::new(T { v: Vec::from([1]) }));
    let u: Value<T> = Rc::new(RefCell::new(<T>::zero_init()));
    MoveConstructible::move_constructor(&u.as_pointer(), { t.as_pointer() });
    let w: Value<T> = Rc::new(RefCell::new(<T>::zero_init()));
    TImpl::construct_1(&w.as_pointer());
    ({ MoveAssignable::move_assign(&w.as_pointer(), u.as_pointer()) });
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
    fn construct(&self, mut x: i32) {
        field!((*self), v).write(vec![x; (x as usize)]);
        field!((*self), n).write(Box::new([x, (x + 1)]));
    }
}
pub trait TImpl {
    fn size(&self) -> i32;
    fn construct_1(&self);
}
impl TImpl for Ptr<T> {
    fn size(&self) -> i32 {
        return (((*(*self).upgrade().deref()).v.len()) as i32);
    }
    fn construct_1(&self) {
        field!((*self), v).write(Vec::new());
    }
}
pub fn __cpp2rust_init_globals() {}
