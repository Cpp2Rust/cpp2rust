extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits, CppRecord, DefaultInitializable, TriviallyDestructible, Constructors)]
#[constructor(constructor_1, i32)]
#[constructor(constructor_2, LvalueRef<Const<Chain >>)]
#[constructor(constructor_3, RvalueRef<Chain >)]
#[byte_size(4)]
pub struct Chain {
    #[offset(0)]
    pub v: i32,
}
impl Chain {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Chain>>) {
        let o = o.as_pointer();
        field!(this, v).write((o.with(|__s| __s.v) + 100));
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Chain>) {
        let o = o.as_pointer();
        field!(this, v).write((o.with(|__s| __s.v) + 1));
        field!(o, v).write(0);
    }
    pub fn add_4(this: LvalueRef<Chain>, mut n: i32) -> LvalueRef<Chain> {
        let this = this.as_pointer();
        {
            field!(this, v).with_mut(|__v| *__v = *__v + n)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn add_5(this: RvalueRef<Chain>, mut n: i32) -> RvalueRef<Chain> {
        let this = this.as_pointer();
        {
            field!(this, v).with_mut(|__v| *__v = *__v + n)
        };
        return RvalueRef::bind((this).clone());
    }
    pub fn take(this: RvalueRef<Chain>, __return: Ptr<Chain>) {
        let this = this.as_pointer();
        Chain::constructor_3(__return.clone(), RvalueRef::bind((this).clone()));
        return;
    }
    pub fn copy(this: LvalueRef<Const<Chain>>, __return: Ptr<Chain>) {
        let this = this.as_pointer();
        Chain::constructor_2(__return.clone(), LvalueRef::bind((this).clone()));
        return;
    }
    pub fn self_(this: RvalueRef<Chain>) -> RvalueRef<Chain> {
        let this = this.as_pointer();
        return RvalueRef::bind((this).clone());
    }
}
pub fn consume_0(c: ParameterObject<Chain>) -> i32 {
    let c = c.as_pointer();
    return c.with(|__s| __s.v);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Chain::constructor_1(1));
    ({
        Chain::add_4(
            LvalueRef::bind(({ Chain::add_4(LvalueRef::bind(a.as_pointer()), 1) }).as_pointer()),
            1,
        )
    })
    .as_pointer();
    assert!(({ (*a.borrow()).v } == 3));
    object!(b0, Chain::constructor_1(5));
    object!(
        b,
        Chain::constructor_3(RvalueRef::bind(
            ({
                Chain::add_5(
                    RvalueRef::bind(
                        ({ Chain::add_5(RvalueRef::bind(b0.as_pointer()), 1) }).as_pointer(),
                    ),
                    1,
                )
            })
            .as_pointer()
        ))
    );
    assert!(({ (*b.borrow()).v } == 8) && ({ (*b0.borrow()).v } == 0));
    object!(c, (Chain), |c| {
        temporary!(__tmp_0: Value<Chain > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            Chain::take(
                RvalueRef::bind(temporary!(
                    __tmp_0,
                    Chain::constructor_1(__tmp_0.as_pointer(), 10)
                )),
                c.clone(),
            )
        })
    });
    assert!(({ (*c.borrow()).v } == 11));
    object!(d, (Chain), |d| ({
        Chain::copy(LvalueRef::bind(c.as_pointer()), d.clone())
    }));
    assert!(({ (*d.borrow()).v } == 111) && ({ (*c.borrow()).v } == 11));
    object!(g, Chain::constructor_1(20));
    {
        temporary!(__tmp_1: Value<Chain > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_1,
                    Chain::constructor_3(
                        __tmp_1.as_pointer(),
                        RvalueRef::bind(
                            ({ Chain::self_(RvalueRef::bind(g.as_pointer()),) }).as_pointer()
                        )
                    )
                );
                consume_0(ParameterObject::bind(__tmp_1.as_pointer()))
            }) == 21)
        )
    };
    object!(e, Chain::constructor_1(30));
    object!(f, (Chain), |f| ({
        Chain::take(RvalueRef::bind(e.as_pointer()), f.clone())
    }));
    assert!(({ (*f.borrow()).v } == 31) && ({ (*e.borrow()).v } == 0));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
