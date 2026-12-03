extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Record, ByteRepr, ZeroInitialization, FnPtrArg, DefaultInitializable, Default)]
#[byte_size(4)]
pub struct Chain {
    #[offset(0)]
    pub v: i32,
}
impl Chain {
    pub fn add_4(this: Ptr<Self>, mut n: i32) -> Ptr<Chain> {
        {
            field!(this, v).with_mut(|__v| *__v = *__v + n)
        };
        return (this).clone();
    }
    pub fn add_5(this: Ptr<Self>, mut n: i32) -> Ptr<Chain> {
        {
            field!(this, v).with_mut(|__v| *__v = *__v + n)
        };
        return (this).clone();
    }
    pub fn take(this: Ptr<Self>, __return: Ptr<Chain>) {
        ConvertibleTo::convert(<RvalueRef<Chain>>::bind((this).clone()), __return.clone());
        return;
    }
    pub fn copy(this: Ptr<Self>, __return: Ptr<Chain>) {
        ConvertibleTo::convert(
            <LvalueRef<Const<Chain>>>::bind((this).clone()),
            __return.clone(),
        );
        return;
    }
    pub fn self_(this: Ptr<Self>) -> Ptr<Chain> {
        return (this).clone();
    }
}
impl ConstructibleFrom<(i32,)> for Chain {
    fn constructor(this: Ptr<Self>, (mut v,): (i32,)) {
        field!(this, v).write(v);
    }
}
impl ConvertibleTo<Chain> for i32 {}
impl ConstructibleFrom<(LvalueRef<Const<i32>>,)> for Chain {
    fn constructor(this: Ptr<Self>, (src,): (LvalueRef<Const<i32>>,)) {
        {
            <Chain as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (copy_constructed(src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Chain> for LvalueRef<Const<i32>> {}
impl ConstructibleFrom<(RvalueRef<i32>,)> for Chain {
    fn constructor(this: Ptr<Self>, (src,): (RvalueRef<i32>,)) {
        {
            <Chain as ConstructibleFrom<(i32,)>>::constructor(
                this,
                (move_constructed(&src.as_pointer()),),
            )
        }
    }
}
impl ConvertibleTo<Chain> for RvalueRef<i32> {}
impl ConstructibleFrom<(LvalueRef<Const<Self>>,)> for Chain {
    fn constructor(this: Ptr<Self>, (o,): (LvalueRef<Const<Chain>>,)) {
        let o = o.as_pointer();
        field!(this, v).write((o.with(|__s| __s.v) + 100));
    }
}
impl CopyConstructible for Chain {}
impl ConvertibleTo<Chain> for LvalueRef<Const<Chain>> {}
impl ConstructibleFrom<(RvalueRef<Self>,)> for Chain {
    fn constructor(this: Ptr<Self>, (o,): (RvalueRef<Chain>,)) {
        let o = o.as_pointer();
        field!(this, v).write((o.with(|__s| __s.v) + 1));
        field!(o, v).write(0);
    }
}
impl MoveConstructible for Chain {}
impl ConvertibleTo<Chain> for RvalueRef<Chain> {}
pub fn consume_0(c: Ptr<Chain>) -> i32 {
    return c.with(|__s| __s.v);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Chain, (i32,), (1,));
    ({ Chain::add_4(({ Chain::add_4(a.as_pointer(), 1) }), 1) });
    assert!(({ (*a.borrow()).v } == 3));
    object!(b0, Chain, (i32,), (5,));
    object!(
        b,
        Chain = <RvalueRef<Chain>>::bind(
            ({ Chain::add_5(({ Chain::add_5(b0.as_pointer(), 1,) }), 1,) })
        )
    );
    assert!(({ (*b.borrow()).v } == 8) && ({ (*b0.borrow()).v } == 0));
    object!(c, Chain, |c| {
        let __tmp_0: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
        ({
            Chain::take(
                {
                    <Chain as ConstructibleFrom<(i32,)>>::constructor(__tmp_0.as_pointer(), (10,));
                    __tmp_0.as_pointer()
                },
                Ptr::clone(&c.clone()),
            )
        })
    });
    assert!(({ (*c.borrow()).v } == 11));
    object!(d, Chain, |d| ({
        Chain::copy(c.as_pointer(), Ptr::clone(&d.clone()))
    }));
    assert!(({ (*d.borrow()).v } == 111) && ({ (*c.borrow()).v } == 11));
    object!(g, Chain, (i32,), (20,));
    assert!(
        (({
            let _c: Value<Chain> = Rc::new(RefCell::new(<Chain>::zero_init()));
            <Chain as ConstructibleFrom<(RvalueRef<Chain>,)>>::constructor(
                _c.as_pointer(),
                (RvalueRef::bind(({ Chain::self_(g.as_pointer()) })),),
            );
            consume_0(_c.as_pointer())
        }) == 21)
    );
    object!(e, Chain, (i32,), (30,));
    object!(f, Chain, |f| ({
        Chain::take(e.as_pointer(), Ptr::clone(&f.clone()))
    }));
    assert!(({ (*f.borrow()).v } == 31) && ({ (*e.borrow()).v } == 0));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
