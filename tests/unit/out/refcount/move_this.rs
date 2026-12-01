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
    VaArg,
    FnPtrArg,
    CppFrom,
    Destructible,
    CopyAssignable,
    MoveAssignable,
    Swappable,
    Default,
)]
#[cpp_from(i32, construct, value)]
#[byte_size(4)]
pub struct Chain {
    #[offset(0)]
    pub v: i32,
}
impl CopyConstructible for Chain {
    fn copy_constructor(this: &Ptr<Self>, o: Ptr<Chain>) {
        field!((*this), v).write((o.with(|__s| __s.v) + 100));
    }
}
impl MoveConstructible for Chain {
    fn move_constructor(this: &Ptr<Self>, o: Ptr<Chain>) {
        field!((*this), v).write((o.with(|__s| __s.v) + 1));
        field!(o, v).write(0);
    }
}
impl Clone for Chain {
    fn clone(&self) -> Self {
        let __src: Value<Chain> = Rc::new(RefCell::new(Chain { v: self.v.clone() }));
        let __v: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
        CopyConstructible::copy_constructor(&__v.as_pointer(), __src.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }
}
pub fn consume_0(mut c: Chain) -> i32 {
    return c.v;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
    ChainImpl::construct(&a.as_pointer(), { 1 });
    ({ ChainImpl::add_4(&({ ChainImpl::add_4(&a.as_pointer(), 1) }), 1) });
    assert!(({ (*a.borrow()).v } == 3));
    let b0: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
    ChainImpl::construct(&b0.as_pointer(), { 5 });
    let b: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
    MoveConstructible::move_constructor(&b.as_pointer(), {
        ({ ChainImpl::add_5(&({ ChainImpl::add_5(&b0.as_pointer(), 1) }), 1) })
    });
    assert!(({ (*b.borrow()).v } == 8) && ({ (*b0.borrow()).v } == 0));
    let c: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
    ({
        ChainImpl::take(
            &Rc::new(RefCell::new({
                let __v: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
                ChainImpl::construct(&__v.as_pointer(), { 10 });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }))
            .as_pointer(),
            Ptr::clone(&c.as_pointer()),
        )
    });
    assert!(({ (*c.borrow()).v } == 11));
    let d: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
    ({ ChainImpl::copy(&c.as_pointer(), Ptr::clone(&d.as_pointer())) });
    assert!(({ (*d.borrow()).v } == 111) && ({ (*c.borrow()).v } == 11));
    let g: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
    ChainImpl::construct(&g.as_pointer(), { 20 });
    assert!(
        (({
            consume_0({
                let __v: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
                MoveConstructible::move_constructor(&__v.as_pointer(), {
                    ({ ChainImpl::self_(&g.as_pointer()) })
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 21)
    );
    let e: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
    ChainImpl::construct(&e.as_pointer(), { 30 });
    let f: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
    ({ ChainImpl::take(&e.as_pointer(), Ptr::clone(&f.as_pointer())) });
    assert!(({ (*f.borrow()).v } == 31) && ({ (*e.borrow()).v } == 0));
    return 0;
}
pub trait ChainImpl {
    fn construct(&self, v: i32);
    fn add_4(&self, n: i32) -> Ptr<Chain>;
    fn add_5(&self, n: i32) -> Ptr<Chain>;
    fn take(&self, this: Ptr<Chain>);
    fn copy(&self, this: Ptr<Chain>);
    fn self_(&self) -> Ptr<Chain>;
}
impl ChainImpl for Ptr<Chain> {
    fn construct(&self, mut v: i32) {
        field!((*self), v).write(v);
    }
    fn add_4(&self, mut n: i32) -> Ptr<Chain> {
        {
            field!((*self), v).with_mut(|__v| *__v = *__v + n)
        };
        return (*self).clone();
    }
    fn add_5(&self, mut n: i32) -> Ptr<Chain> {
        {
            field!((*self), v).with_mut(|__v| *__v = *__v + n)
        };
        return (*self).clone();
    }
    fn take(&self, this: Ptr<Chain>) {
        MoveConstructible::move_constructor(&this, { (*self).clone() });
        return;
    }
    fn copy(&self, this: Ptr<Chain>) {
        CopyConstructible::copy_constructor(&this, { (*self).clone() });
        return;
    }
    fn self_(&self) -> Ptr<Chain> {
        return (*self).clone();
    }
}
pub fn __cpp2rust_init_globals() {}
