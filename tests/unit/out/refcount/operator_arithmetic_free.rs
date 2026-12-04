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
    TriviallyDefaultConstructible,
    TriviallyCopyable,
    Default,
    Conversions,
)]
#[conversions(copy, move)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
pub fn operator_add_0(a: Ptr<S>, b: Ptr<S>) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } + { b.with(|__s| __s.v) }),
    };
}
pub fn operator_sub_1(a: Ptr<S>, b: Ptr<S>) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } - { b.with(|__s| __s.v) }),
    };
}
pub fn operator_mul_2(a: Ptr<S>, b: Ptr<S>) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } * { b.with(|__s| __s.v) }),
    };
}
pub fn operator_div_3(a: Ptr<S>, b: Ptr<S>) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } / { b.with(|__s| __s.v) }),
    };
}
pub fn operator_rem_4(a: Ptr<S>, b: Ptr<S>) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } % { b.with(|__s| __s.v) }),
    };
}
pub fn operator_pos_5(a: Ptr<S>) -> S {
    return S {
        v: a.with(|__s| __s.v),
    };
}
pub fn operator_neg_6(a: Ptr<S>) -> S {
    return S {
        v: -a.with(|__s| __s.v),
    };
}
pub fn operator_inc_7(a: Ptr<S>) -> Ptr<S> {
    field!(a, v).with_mut(|__v| {
        __v.prefix_inc();
    });
    return (a).clone();
}
pub fn operator_post_inc_8(a: Ptr<S>, mut _a1: i32) -> S {
    let mut old: S = (*a.upgrade().deref());
    field!(a, v).with_mut(|__v| {
        __v.prefix_inc();
    });
    return old;
}
pub fn operator_dec_9(a: Ptr<S>) -> Ptr<S> {
    field!(a, v).with_mut(|__v| {
        __v.prefix_dec();
    });
    return (a).clone();
}
pub fn operator_post_dec_10(a: Ptr<S>, mut _a1: i32) -> S {
    let mut old: S = (*a.upgrade().deref());
    field!(a, v).with_mut(|__v| {
        __v.prefix_dec();
    });
    return old;
}
pub fn operator_add_11(a: Ptr<S>, mut b: i32) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } + { b }),
    };
}
pub fn operator_add_12(mut a: i32, b: Ptr<S>) -> S {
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
    assert!(({ ({ operator_add_0(a.as_pointer(), b.as_pointer(),) }).v } == 9));
    assert!(({ ({ operator_sub_1(a.as_pointer(), b.as_pointer(),) }).v } == 5));
    assert!(({ ({ operator_mul_2(a.as_pointer(), b.as_pointer(),) }).v } == 14));
    assert!(({ ({ operator_div_3(a.as_pointer(), b.as_pointer(),) }).v } == 3));
    assert!(({ ({ operator_rem_4(a.as_pointer(), b.as_pointer(),) }).v } == 1));
    assert!(({ ({ operator_pos_5(a.as_pointer(),) }).v } == 7));
    assert!(({ ({ operator_neg_6(a.as_pointer(),) }).v } == -7_i32));
    assert!((({ operator_inc_7(a.as_pointer(),) }).with(|__s| (__s).v) == 8));
    assert!(({ ({ operator_post_inc_8(a.as_pointer(), 0,) }).v } == 8));
    assert!(({ (*a.borrow()).v } == 9));
    assert!((({ operator_dec_9(a.as_pointer(),) }).with(|__s| (__s).v) == 8));
    assert!(({ ({ operator_post_dec_10(a.as_pointer(), 0,) }).v } == 8));
    assert!(({ (*a.borrow()).v } == 7));
    assert!(({ ({ operator_add_11(a.as_pointer(), 1,) }).v } == 8));
    assert!(({ ({ operator_add_12(1, a.as_pointer(),) }).v } == 8));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
