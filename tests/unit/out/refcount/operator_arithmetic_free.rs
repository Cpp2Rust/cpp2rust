#![feature(arbitrary_self_types)]
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
pub fn operator_add_0(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return S {
        v: ({ a.with(|__s| __s.v) } + { b.with(|__s| __s.v) }),
    };
}
pub fn operator_sub_1(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return S {
        v: ({ a.with(|__s| __s.v) } - { b.with(|__s| __s.v) }),
    };
}
pub fn operator_mul_2(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return S {
        v: ({ a.with(|__s| __s.v) } * { b.with(|__s| __s.v) }),
    };
}
pub fn operator_div_3(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return S {
        v: ({ a.with(|__s| __s.v) } / { b.with(|__s| __s.v) }),
    };
}
pub fn operator_rem_4(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return S {
        v: ({ a.with(|__s| __s.v) } % { b.with(|__s| __s.v) }),
    };
}
pub fn operator_pos_5(a: LvalueRef<Const<S>>) -> S {
    let a = a.as_pointer();
    return S {
        v: a.with(|__s| __s.v),
    };
}
pub fn operator_neg_6(a: LvalueRef<Const<S>>) -> S {
    let a = a.as_pointer();
    return S {
        v: -a.with(|__s| __s.v),
    };
}
pub fn operator_inc_7(a: LvalueRef<S>) -> LvalueRef<S> {
    let a = a.as_pointer();
    field!(a, v).with_mut(|__v| {
        __v.prefix_inc();
    });
    return LvalueRef::bind((a).clone());
}
pub fn operator_post_inc_8(a: LvalueRef<S>, mut _a1: i32) -> S {
    let a = a.as_pointer();
    let mut old: S = a.read();
    field!(a, v).with_mut(|__v| {
        __v.prefix_inc();
    });
    return old;
}
pub fn operator_dec_9(a: LvalueRef<S>) -> LvalueRef<S> {
    let a = a.as_pointer();
    field!(a, v).with_mut(|__v| {
        __v.prefix_dec();
    });
    return LvalueRef::bind((a).clone());
}
pub fn operator_post_dec_10(a: LvalueRef<S>, mut _a1: i32) -> S {
    let a = a.as_pointer();
    let mut old: S = a.read();
    field!(a, v).with_mut(|__v| {
        __v.prefix_dec();
    });
    return old;
}
pub fn operator_add_11(a: LvalueRef<Const<S>>, mut b: i32) -> S {
    let a = a.as_pointer();
    return S {
        v: ({ a.with(|__s| __s.v) } + { b }),
    };
}
pub fn operator_add_12(mut a: i32, b: LvalueRef<Const<S>>) -> S {
    let b = b.as_pointer();
    return S {
        v: ({ a } + { b.with(|__s| __s.v) }),
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 7 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    assert!(
        ({
            ({
                operator_add_0(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
            .v
        } == 9)
    );
    assert!(
        ({
            ({
                operator_sub_1(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
            .v
        } == 5)
    );
    assert!(
        ({
            ({
                operator_mul_2(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
            .v
        } == 14)
    );
    assert!(
        ({
            ({
                operator_div_3(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
            .v
        } == 3)
    );
    assert!(
        ({
            ({
                operator_rem_4(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
            .v
        } == 1)
    );
    assert!(({ ({ operator_pos_5(LvalueRef::bind(a.as_pointer()),) }).v } == 7));
    assert!(({ ({ operator_neg_6(LvalueRef::bind(a.as_pointer()),) }).v } == -7_i32));
    assert!(
        (({ operator_inc_7(LvalueRef::bind(a.as_pointer()),) })
            .as_pointer()
            .with(|__s| (__s).v)
            == 8)
    );
    assert!(({ ({ operator_post_inc_8(LvalueRef::bind(a.as_pointer()), 0,) }).v } == 8));
    assert!(({ (*a.borrow()).v } == 9));
    assert!(
        (({ operator_dec_9(LvalueRef::bind(a.as_pointer()),) })
            .as_pointer()
            .with(|__s| (__s).v)
            == 8)
    );
    assert!(({ ({ operator_post_dec_10(LvalueRef::bind(a.as_pointer()), 0,) }).v } == 8));
    assert!(({ (*a.borrow()).v } == 7));
    assert!(({ ({ operator_add_11(LvalueRef::bind(a.as_pointer()), 1,) }).v } == 8));
    assert!(({ ({ operator_add_12(1, LvalueRef::bind(a.as_pointer()),) }).v } == 8));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
