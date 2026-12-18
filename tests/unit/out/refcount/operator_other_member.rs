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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Static {}
impl Static {
    pub fn operator_call(mut a: i32, mut b: i32) -> i32 {
        return (a * b);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn operator_call_1(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.v);
    }
    pub fn operator_call_2(this: LvalueRef<Const<Self>>, mut a: i32) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.v) + a);
    }
    pub fn operator_call_3(this: LvalueRef<Const<Self>>, mut a: i32, mut b: i32) -> i32 {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.v) + a) + b);
    }
    pub fn operator_comma(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return S {
            v: ({ (this.with(|__s| __s.v) * 10) } + { o.with(|__s| __s.v) }),
        };
    }
    pub fn to_i32(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.v);
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_pointer();
        return (this.with(|__s| __s.v) != 0);
    }
}
operators!(
    S,
    is_equal = |__lhs, __rhs| {
        ({ ({ S::to_i32(LvalueRef::bind((__lhs).clone())) }) } == {
            ({ S::to_i32(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({ ({ S::to_i32(LvalueRef::bind((__lhs).clone())) }) } != {
            ({ S::to_i32(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_less = |__lhs, __rhs| {
        ({ ({ S::to_i32(LvalueRef::bind((__lhs).clone())) }) } < {
            ({ S::to_i32(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_greater = |__lhs, __rhs| {
        ({ ({ S::to_i32(LvalueRef::bind((__lhs).clone())) }) } > {
            ({ S::to_i32(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({ ({ S::to_i32(LvalueRef::bind((__lhs).clone())) }) } <= {
            ({ S::to_i32(LvalueRef::bind((__rhs).clone())) })
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({ ({ S::to_i32(LvalueRef::bind((__lhs).clone())) }) } >= {
            ({ S::to_i32(LvalueRef::bind((__rhs).clone())) })
        })
    },
    comma = |__lhs, __rhs| -> S {
        ({
            S::operator_comma(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 3 }));
    let t: Value<S> = Rc::new(RefCell::new(S { v: 4 }));
    assert!((({ S::operator_call_1(LvalueRef::bind(s.as_pointer()),) }) == 3));
    assert!((({ S::operator_call_2(LvalueRef::bind(s.as_pointer()), 1,) }) == 4));
    assert!((({ S::operator_call_3(LvalueRef::bind(s.as_pointer()), 1, 2,) }) == 6));
    assert!(
        ({
            ({
                S::operator_comma(
                    LvalueRef::bind(s.as_pointer()),
                    LvalueRef::bind(t.as_pointer()),
                )
            })
            .v
        } == 34)
    );
    let mut i: i32 = ({ S::to_i32(LvalueRef::bind(s.as_pointer())) });
    assert!((i == 3));
    assert!(((({ S::to_i32(LvalueRef::bind(s.as_pointer()),) }) + 1) == 4));
    if ({ S::to_bool(LvalueRef::bind(s.as_pointer())) }) {
        assert!(({ S::to_bool(LvalueRef::bind(s.as_pointer()),) }));
    } else {
        assert!((false));
    }
    let z: Value<S> = Rc::new(RefCell::new(S { v: 0 }));
    assert!(({ S::to_bool(LvalueRef::bind(s.as_pointer()),) }));
    assert!((!({ S::to_bool(LvalueRef::bind(z.as_pointer()),) })));
    assert!(
        (({ S::to_bool(LvalueRef::bind(s.as_pointer()),) })
            && (!({ S::to_bool(LvalueRef::bind(z.as_pointer()),) })))
    );
    let st: Value<Static> = Rc::new(RefCell::new(<Static>::default()));
    assert!((({ Static::operator_call(6, 7,) }) == 42));
    {
        temporary!(__tmp_0: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                S::operator_call_1(LvalueRef::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new(S { v: 5 }))
                )))
            }) == 5)
        )
    };
    {
        temporary!(__tmp_1: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                S::operator_call_3(
                    LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(S { v: 5 })))),
                    1,
                    1,
                )
            }) == 7)
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
