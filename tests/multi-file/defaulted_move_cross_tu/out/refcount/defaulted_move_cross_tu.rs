extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, CppFrom, Destructible, Swappable)]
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
impl MoveConstructible for S {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<S>) {
        field!((*this), v).write(field!(_a0, v).with_mut(std::mem::take));
        field!((*this), n).write(Box::new(std::array::from_fn::<_, 2, _>(|__i: usize| {
            (*_a0.upgrade().deref()).n[(__i) as usize]
        })));
    }
}
impl MoveAssignable for S {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<S>) -> Ptr<S> {
        field!((*this), v).with_mut(|__b0| {
            (*__b0) = field!(_a0, v).with_mut(std::mem::take);
        });
        {
            let mut __tmp_0 = { (array_field_ptr!((*this), n)).to_any() };
            __tmp_0.memcpy(&(array_field_ptr!(_a0, n)).to_any(), 8_usize);
            (__tmp_0).clone()
        };
        return (*this).clone();
    }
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
    CopyConstructible,
    CopyAssignable,
    Swappable,
    Default,
)]
#[byte_size(24)]
pub struct T {
    #[offset(0)]
    #[byte_size(24)]
    pub v: Vec<i32>,
}
impl MoveConstructible for T {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<T>) {
        field!((*this), v).write(field!(_a0, v).with_mut(std::mem::take));
    }
}
impl MoveAssignable for T {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<T>) -> Ptr<T> {
        field!((*this), v).with_mut(|__b0| {
            (*__b0) = field!(_a0, v).with_mut(std::mem::take);
        });
        return (*this).clone();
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
    let s: Value<S> = Rc::new(RefCell::new({
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        SImpl::construct(&__v.as_pointer(), { 2 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!((({ sum_0(s.as_pointer(),) }) == 7));
    assert!((({ shuffle_1(3,) }) == 10));
    let t: Value<T> = Rc::new(RefCell::new(T {
        v: Vec::from([1, 2]),
    }));
    assert!((({ TImpl::size(&t.as_pointer(),) }) == 2));
    return 0;
}
pub fn shuffle_1(mut x: i32) -> i32 {
    let a: Value<S> = Rc::new(RefCell::new({
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        SImpl::construct(&__v.as_pointer(), { x });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let b: Value<S> = Rc::new(RefCell::new({
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        MoveConstructible::move_constructor(&__v.as_pointer(), { a.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(({ (*a.borrow()).v.is_empty() }));
    let c: Value<S> = Rc::new(RefCell::new({
        let __v: Value<S> = Rc::new(RefCell::new(<S>::zero_init()));
        SImpl::construct(&__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    ({ MoveAssignable::move_assign(&c.as_pointer(), b.as_pointer()) });
    assert!(({ (*b.borrow()).v.is_empty() }));
    let t: Value<T> = Rc::new(RefCell::new(T { v: Vec::from([1]) }));
    let u: Value<T> = Rc::new(RefCell::new({
        let __v: Value<T> = Rc::new(RefCell::new(<T>::zero_init()));
        MoveConstructible::move_constructor(&__v.as_pointer(), { t.as_pointer() });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let w: Value<T> = Rc::new(RefCell::new(<T>::default()));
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
}
impl TImpl for Ptr<T> {
    fn size(&self) -> i32 {
        return (((*(*self).upgrade().deref()).v.len()) as i32);
    }
}
pub fn __cpp2rust_init_globals() {}
