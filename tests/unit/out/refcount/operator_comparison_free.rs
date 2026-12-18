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
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
operators!(
    S,
    is_equal = |__lhs, __rhs| {
        ({
            operator_eq_0(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({
            operator_ne_1(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            operator_lt_2(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_greater = |__lhs, __rhs| {
        ({
            operator_gt_3(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({
            operator_le_4(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({
            operator_ge_5(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
operators!(
    S,
    i32,
    is_less =
        |__lhs, __rhs| { ({ operator_lt_6(LvalueRef::bind((__lhs).clone()), (__rhs.read()),) }) },
);
operators!(
    i32,
    S,
    is_less =
        |__lhs, __rhs| { ({ operator_lt_7((__lhs.read()), LvalueRef::bind((__rhs).clone()),) }) },
);
pub fn operator_eq_0(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.v) } == { b.with(|__s| __s.v) });
}
pub fn operator_ne_1(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.v) } != { b.with(|__s| __s.v) });
}
pub fn operator_lt_2(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.v) } < { b.with(|__s| __s.v) });
}
pub fn operator_gt_3(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.v) } > { b.with(|__s| __s.v) });
}
pub fn operator_le_4(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.v) } <= { b.with(|__s| __s.v) });
}
pub fn operator_ge_5(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> bool {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.v) } >= { b.with(|__s| __s.v) });
}
pub fn operator_lt_6(a: LvalueRef<Const<S>>, mut b: i32) -> bool {
    let a = a.as_pointer();
    return ({ a.with(|__s| __s.v) } < { b });
}
pub fn operator_lt_7(mut a: i32, b: LvalueRef<Const<S>>) -> bool {
    let b = b.as_pointer();
    return ({ a } < { b.with(|__s| __s.v) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct V {
    #[offset(0)]
    pub v: i32,
}
operators!(
    V,
    is_equal = |__lhs, __rhs| {
        ({
            operator_eq_8({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({
            operator_ne_9({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            operator_lt_10({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        })
    },
    is_greater = |__lhs, __rhs| {
        ({
            operator_gt_11({ (*__lhs.upgrade().deref()) }, {
                (*__rhs.upgrade().deref())
            })
        })
    },
);
pub fn operator_eq_8(mut a: V, mut b: V) -> bool {
    return (a.v == b.v);
}
pub fn operator_ne_9(mut a: V, mut b: V) -> bool {
    return (a.v != b.v);
}
pub fn operator_lt_10(mut a: V, mut b: V) -> bool {
    return (a.v < b.v);
}
pub fn operator_gt_11(mut a: V, mut b: V) -> bool {
    return (a.v > b.v);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut x: V = V { v: 1 };
    let mut y: V = V { v: 2 };
    let mut z: V = V { v: 1 };
    assert!(({ operator_eq_8(x, z,) }));
    assert!(({ operator_ne_9(x, y,) }));
    assert!(({ operator_lt_10(x, y,) }));
    assert!(({ operator_gt_11(y, x,) }));
    assert!((!({ operator_lt_10(y, x,) })));
    let a: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    let c: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    assert!(
        ({
            operator_eq_0(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        })
    );
    assert!(
        ({
            operator_ne_1(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })
    );
    assert!(
        ({
            operator_lt_2(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })
    );
    assert!(
        ({
            operator_gt_3(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        })
    );
    assert!(
        ({
            operator_le_4(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        })
    );
    assert!(
        ({
            operator_ge_5(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            operator_lt_2(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }))
    );
    assert!(({ operator_lt_6(LvalueRef::bind(a.as_pointer()), 5,) }));
    assert!(({ operator_lt_7(0, LvalueRef::bind(a.as_pointer()),) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
