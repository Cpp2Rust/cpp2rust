extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(
    Copy,
    Clone,
    Record,
    ByteRepr,
    ZeroInitialization,
    VaArg,
    FnPtrArg,
    CopyConstructible,
    MoveConstructible,
    CopyAssignable,
    MoveAssignable,
    Default,
)]
#[byte_size(4)]
pub struct Data {
    #[offset(0)]
    pub v: i32,
}
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, Default)]
#[byte_size(16)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub data: Option<Value<Data>>,
    #[offset(8)]
    pub n: i32,
}
impl MoveConstructible for Holder {
    fn move_constructor(this: &Ptr<Self>, _a0: Ptr<Holder>) {
        field!((*this), data)
            .write(field!(_a0, data).with_mut(|__v: &mut Option<Value<Data>>| __v.take()));
        field!((*this), n).write({ (*_a0.upgrade().deref()).n });
    }
}
impl MoveAssignable for Holder {
    fn move_assign(this: &Ptr<Self>, _a0: Ptr<Holder>) -> Ptr<Holder> {
        field!((*this), data).with_mut(|__b0| {
            (*__b0) = field!(_a0, data).with_mut(|__v: &mut Option<Value<Data>>| __v.take());
        });
        field!((*this), n).write({ (*_a0.upgrade().deref()).n });
        return (*this).clone();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let h: Value<Holder> = Rc::new(RefCell::new(<Holder>::default()));
    (*h.borrow_mut()).n = 1;
    let mut hp: Ptr<Holder> = (h.as_pointer());
    {
        let _p: Ptr<_> = Ptr::alloc(Data { v: 3 });
        field_ptr!(hp, data).write(_p.to_owned_opt())
    };
    assert!(
        ({ (*h.borrow()).data.clone() }
            .as_pointer()
            .with(|__s| __s.v)
            == 3)
    );
    ({ HolderImpl::set(&h.as_pointer(), Ptr::alloc(Data { v: 4 })) });
    assert!(
        (hp.with(|__s| __s.data.clone())
            .as_pointer()
            .with(|__s| __s.v)
            == 4)
    );
    {
        let __rhs = hp.with(|__s| __s.n);
        field!(hp.with(|__s| __s.data.clone()).as_pointer(), v).with_mut(|__v| *__v = *__v + __rhs)
    };
    assert!(
        ({ (*h.borrow()).data.clone() }
            .as_pointer()
            .with(|__s| __s.v)
            == 5)
    );
    return 0;
}
pub trait HolderImpl {
    fn set(&self, p: Ptr<Data>);
}
impl HolderImpl for Ptr<Holder> {
    fn set(&self, mut p: Ptr<Data>) {
        {
            let _p: Ptr<_> = (p).clone();
            field_ptr!((*self), data).write(_p.to_owned_opt())
        };
    }
}
pub fn __cpp2rust_init_globals() {}
