extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Record, ByteRepr, ZeroInitialization, VaArg, FnPtrArg, MoveCtor, CppFrom, Default)]
#[cpp_from(i32, new, value)]
#[byte_size(4)]
pub struct Chain {
    #[offset(0)]
    pub v: i32,
}
impl Clone for Chain {
    fn clone(&self) -> Self {
        let __src: Value<Chain> = Rc::new(RefCell::new(Chain { v: self.v.clone() }));
        let __v: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
        ChainImpl::copy_from(&__v.as_pointer(), __src.as_pointer());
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
    let a: Value<Chain> = Rc::new(RefCell::new({
        let __v: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
        ChainImpl::new(&__v.as_pointer(), { 1 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    ({ ChainImpl::add_4(&({ ChainImpl::add_4(&a.as_pointer(), 1) }), 1) });
    assert!(({ ({ (*a.borrow()).v } == 3) }));
    let b0: Value<Chain> = Rc::new(RefCell::new({
        let __v: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
        ChainImpl::new(&__v.as_pointer(), { 5 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut b: Chain = {
        let __v: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
        ChainImpl::move_from(&__v.as_pointer(), {
            ({ ChainImpl::add_5(&({ ChainImpl::add_5(&b0.as_pointer(), 1) }), 1) })
        });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
    assert!(({ (b.v == 8) && ({ (*b0.borrow()).v } == 0) }));
    let c: Value<Chain> = Rc::new(RefCell::new(
        ({
            ChainImpl::take(
                &Rc::new(RefCell::new({
                    let __v: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
                    ChainImpl::new(&__v.as_pointer(), { 10 });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }))
                .as_pointer(),
            )
        }),
    ));
    assert!(({ ({ (*c.borrow()).v } == 11) }));
    let mut d: Chain = ({ ChainImpl::copy(&c.as_pointer()) });
    assert!(({ (d.v == 111) && ({ (*c.borrow()).v } == 11) }));
    let g: Value<Chain> = Rc::new(RefCell::new({
        let __v: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
        ChainImpl::new(&__v.as_pointer(), { 20 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    assert!(
        (({
            consume_0({
                let __v: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
                ChainImpl::move_from(&__v.as_pointer(), {
                    ({ ChainImpl::self_(&g.as_pointer()) })
                });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }) == 21)
    );
    let e: Value<Chain> = Rc::new(RefCell::new({
        let __v: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
        ChainImpl::new(&__v.as_pointer(), { 30 });
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
    let mut f: Chain = ({ ChainImpl::take(&e.as_pointer()) });
    assert!(({ (f.v == 31) && ({ (*e.borrow()).v } == 0) }));
    return 0;
}
pub trait ChainImpl {
    fn new(&self, v: i32);
    fn copy_from(&self, o: Ptr<Chain>);
    fn move_from(&self, o: Ptr<Chain>);
    fn add_4(&self, n: i32) -> Ptr<Chain>;
    fn add_5(&self, n: i32) -> Ptr<Chain>;
    fn take(&self) -> Chain;
    fn copy(&self) -> Chain;
    fn self_(&self) -> Ptr<Chain>;
}
impl ChainImpl for Ptr<Chain> {
    fn new(&self, mut v: i32) {
        {
            let __f = v;
            self.with_mut(|__s| __s.v = __f);
        }
    }
    fn copy_from(&self, o: Ptr<Chain>) {
        {
            let __f = (o.with(|__s| __s.v) + 100);
            self.with_mut(|__s| __s.v = __f);
        }
    }
    fn move_from(&self, o: Ptr<Chain>) {
        {
            let __f = (o.with(|__s| __s.v) + 1);
            self.with_mut(|__s| __s.v = __f);
        }
        field!(o, v).write(0);
    }
    fn add_4(&self, mut n: i32) -> Ptr<Chain> {
        {
            let __rhs = n;
            field!((*self), v).with_mut(|__v| *__v = *__v + __rhs)
        };
        return (*self).clone();
    }
    fn add_5(&self, mut n: i32) -> Ptr<Chain> {
        {
            let __rhs = n;
            field!((*self), v).with_mut(|__v| *__v = *__v + __rhs)
        };
        return (*self).clone();
    }
    fn take(&self) -> Chain {
        return {
            let __v: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
            ChainImpl::move_from(&__v.as_pointer(), { (*self).clone() });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn copy(&self) -> Chain {
        return {
            let __v: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
            ChainImpl::copy_from(&__v.as_pointer(), { (*self).clone() });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn self_(&self) -> Ptr<Chain> {
        return (*self).clone();
    }
}
pub fn __cpp2rust_init_globals() {}
