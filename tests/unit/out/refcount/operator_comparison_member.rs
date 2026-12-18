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
impl S {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } == { o.with(|__s| __s.v) });
    }
    pub fn operator_ne(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } != { o.with(|__s| __s.v) });
    }
    pub fn operator_lt_3(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } < { o.with(|__s| __s.v) });
    }
    pub fn operator_gt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } > { o.with(|__s| __s.v) });
    }
    pub fn operator_le(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } <= { o.with(|__s| __s.v) });
    }
    pub fn operator_ge(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> bool {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } >= { o.with(|__s| __s.v) });
    }
    pub fn operator_lt_7(this: LvalueRef<Const<Self>>, mut o: i32) -> bool {
        let this = this.as_pointer();
        return (this.with(|__s| __s.v) < o);
    }
}
operators!(
    S,
    is_equal = |__lhs, __rhs| {
        ({
            S::operator_eq(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_not_equal = |__lhs, __rhs| {
        ({
            S::operator_ne(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less = |__lhs, __rhs| {
        ({
            S::operator_lt_3(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_greater = |__lhs, __rhs| {
        ({
            S::operator_gt(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_less_equal = |__lhs, __rhs| {
        ({
            S::operator_le(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
    is_greater_equal = |__lhs, __rhs| {
        ({
            S::operator_ge(
                LvalueRef::bind((__lhs).clone()),
                LvalueRef::bind((__rhs).clone()),
            )
        })
    },
);
operators!(
    S,
    i32,
    is_less = |__lhs, __rhs| {
        ({ S::operator_lt_7(LvalueRef::bind((__lhs).clone()), (__rhs.read())) })
    },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 2 }));
    let c: Value<S> = Rc::new(RefCell::new(S { v: 1 }));
    assert!(
        ({
            S::operator_eq(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        })
    );
    assert!(
        ({
            S::operator_ne(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })
    );
    assert!(
        ({
            S::operator_lt_3(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })
    );
    assert!(
        ({
            S::operator_gt(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        })
    );
    assert!(
        ({
            S::operator_le(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        })
    );
    assert!(
        ({
            S::operator_ge(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        })
    );
    assert!(
        (!({
            S::operator_lt_3(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }))
    );
    assert!(({ S::operator_lt_7(LvalueRef::bind(a.as_pointer()), 5,) }));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
