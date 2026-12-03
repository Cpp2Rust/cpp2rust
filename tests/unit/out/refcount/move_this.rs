extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Record, ByteRepr, ZeroInitialization, FnPtrArg, ConstructibleFrom, DefaultInitializable, Default,
)]
#[constructible_from(i32, construct, value)]
#[byte_size(4)]
pub struct Chain {
    #[offset(0)]
    pub v: i32,
}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for Chain {
    fn constructor(this: &Ptr<Self>, (o,): (LvalueRef<Const<Chain>>,)) {
        let o = o.as_pointer();
        field!((*this), v).write((o.with(|__s| __s.v) + 100));
    }
}
impl CopyConstructible for Chain {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for Chain {
    fn constructor(this: &Ptr<Self>, (o,): (RvalueRef<Chain>,)) {
        let o = o.as_pointer();
        field!((*this), v).write((o.with(|__s| __s.v) + 1));
        field!(o, v).write(0);
    }
}
impl MoveConstructible for Chain {}
pub fn consume_0(c: Ptr<Chain>) -> i32 {
    return c.with(|__s| __s.v);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Chain(1));
    ({ ChainImpl::add_4(&({ ChainImpl::add_4(&a.as_pointer(), 1) }), 1) });
    assert!(({ (*a.borrow()).v } == 3));
    object!(b0, Chain(5));
    object!(
        b,
        Chain,
        RvalueRef::bind(({ ChainImpl::add_5(&({ ChainImpl::add_5(&b0.as_pointer(), 1,) }), 1,) }))
    );
    assert!(({ (*b.borrow()).v } == 8) && ({ (*b0.borrow()).v } == 0));
    object!(c, Chain, |c| {
        let __tmp_0: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
        ({
            ChainImpl::take(
                &{
                    ChainImpl::construct(&__tmp_0.as_pointer(), 10);
                    __tmp_0.as_pointer()
                },
                Ptr::clone(c),
            )
        })
    });
    assert!(({ (*c.borrow()).v } == 11));
    object!(d, Chain, |d| ({
        ChainImpl::copy(&c.as_pointer(), Ptr::clone(d))
    }));
    assert!(({ (*d.borrow()).v } == 111) && ({ (*c.borrow()).v } == 11));
    object!(g, Chain(20));
    assert!(
        (({
            let _c: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
            <Chain as ConstructibleFrom<(RvalueRef<Chain>,)>>::constructor(
                &_c.as_pointer(),
                (RvalueRef::bind(({ ChainImpl::self_(&g.as_pointer()) })),),
            );
            consume_0(_c.as_pointer())
        }) == 21)
    );
    object!(e, Chain(30));
    object!(f, Chain, |f| ({
        ChainImpl::take(&e.as_pointer(), Ptr::clone(f))
    }));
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
        <Chain as ConstructibleFrom<(RvalueRef<Chain>,)>>::constructor(
            &this,
            (RvalueRef::bind((*self).clone()),),
        );
        return;
    }
    fn copy(&self, this: Ptr<Chain>) {
        <Chain as ConstructibleFrom<(LvalueRef<Const<Chain>>,)>>::constructor(
            &this,
            (LvalueRef::bind((*self).clone()),),
        );
        return;
    }
    fn self_(&self) -> Ptr<Chain> {
        return (*self).clone();
    }
}
pub fn __cpp2rust_init_globals() {}
