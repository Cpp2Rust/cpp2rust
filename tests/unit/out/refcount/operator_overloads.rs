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
    pub fn operator_eq_1(this: LvalueRef<Const<Self>>, mut o: i32) -> i32 {
        let this = this.as_pointer();
        return if (this.with(|__s| __s.v) == o) { 1 } else { 0 };
    }
    pub fn operator_eq_2(this: LvalueRef<Const<Self>>, mut o: i64) -> i32 {
        let this = this.as_pointer();
        return if ((this.with(|__s| __s.v) as i64) == o) {
            2
        } else {
            0
        };
    }
    pub fn operator_eq_3(this: LvalueRef<Const<Self>>, mut o: f64) -> i32 {
        let this = this.as_pointer();
        return if ((this.with(|__s| __s.v) as f64) == o) {
            3
        } else {
            0
        };
    }
    pub fn operator_add(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> i32 {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } + { o.with(|__s| __s.v) });
    }
    pub fn operator_sub(this: LvalueRef<Const<Self>>, mut o: S) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.v) - o.v);
    }
    pub fn operator_mul_6(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> i32 {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return ({ this.with(|__s| __s.v) } * { o.with(|__s| __s.v) });
    }
    pub fn operator_mul_7(this: LvalueRef<Const<Self>>, mut o: i32) -> i32 {
        let this = this.as_pointer();
        return ((this.with(|__s| __s.v) * o) + 1);
    }
}
operators!(
    S,
    multiplication = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                S::operator_mul_6(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        );
    },
    division = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                operator_div_0(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        );
    },
    remainder = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                operator_rem_1({ (*__lhs.upgrade().deref()) }, {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    },
    addition = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                S::operator_add(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        );
    },
    subtraction = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({
                S::operator_sub(LvalueRef::bind((__lhs).clone()), {
                    (*__rhs.upgrade().deref())
                })
            }),
        );
    },
);
operators!(
    S,
    i32,
    equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(({ S::operator_eq_1(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
    is_equal = |__lhs, __rhs| {
        (({ S::operator_eq_1(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }) != 0)
    },
    multiplication = |__return, __lhs, __rhs| -> i32 {
        __return.write(({ S::operator_mul_7(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
    division = |__return, __lhs, __rhs| -> i32 {
        __return.write(({ operator_div_2({ (*__lhs.upgrade().deref()) }, (__rhs.read())) }));
    },
    remainder = |__return, __lhs, __rhs| -> i32 {
        __return.write(({ operator_rem_3(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
);
operators!(
    i32,
    S,
    equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(({ operator_eq_4((__lhs.read()), { (*__rhs.upgrade().deref()) }) }));
    },
    is_equal = |__lhs, __rhs| {
        (({ operator_eq_4((__lhs.read()), { (*__rhs.upgrade().deref()) }) }) != 0)
    },
);
operators!(
    S,
    i64,
    equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(({ S::operator_eq_2(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
    is_equal = |__lhs, __rhs| {
        (({ S::operator_eq_2(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }) != 0)
    },
    multiplication = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({ S::operator_mul_7(LvalueRef::bind((__lhs).clone()), ((__rhs.read()) as i32)) }),
        );
    },
    division = |__return, __lhs, __rhs| -> i32 {
        __return
            .write(({ operator_div_2({ (*__lhs.upgrade().deref()) }, ((__rhs.read()) as i32)) }));
    },
    remainder = |__return, __lhs, __rhs| -> i32 {
        __return
            .write(({ operator_rem_3(LvalueRef::bind((__lhs).clone()), ((__rhs.read()) as i32)) }));
    },
);
operators!(
    i64,
    S,
    equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(({ operator_eq_5((__lhs.read()), LvalueRef::bind((__rhs).clone())) }));
    },
    is_equal = |__lhs, __rhs| {
        (({ operator_eq_5((__lhs.read()), LvalueRef::bind((__rhs).clone())) }) != 0)
    },
);
operators!(
    S,
    f64,
    equal = |__return, __lhs, __rhs| -> i32 {
        __return.write(({ S::operator_eq_3(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
    is_equal = |__lhs, __rhs| {
        (({ S::operator_eq_3(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }) != 0)
    },
    multiplication = |__return, __lhs, __rhs| -> i32 {
        __return.write(
            ({ S::operator_mul_7(LvalueRef::bind((__lhs).clone()), ((__rhs.read()) as i32)) }),
        );
    },
    division = |__return, __lhs, __rhs| -> i32 {
        __return
            .write(({ operator_div_2({ (*__lhs.upgrade().deref()) }, ((__rhs.read()) as i32)) }));
    },
    remainder = |__return, __lhs, __rhs| -> i32 {
        __return
            .write(({ operator_rem_3(LvalueRef::bind((__lhs).clone()), ((__rhs.read()) as i32)) }));
    },
);
pub fn operator_div_0(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> i32 {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return ({ a.with(|__s| __s.v) } / { b.with(|__s| __s.v) });
}
pub fn operator_div_2(mut a: S, mut b: i32) -> i32 {
    return ((a.v / b) + 1);
}
pub fn operator_rem_1(mut a: S, mut b: S) -> i32 {
    return (a.v % b.v);
}
pub fn operator_rem_3(a: LvalueRef<Const<S>>, mut b: i32) -> i32 {
    let a = a.as_pointer();
    return (({ a.with(|__s| __s.v) } % { b }) + 1);
}
pub fn operator_eq_4(mut a: i32, mut b: S) -> i32 {
    return if (a == b.v) { 4 } else { 0 };
}
pub fn operator_eq_5(mut a: i64, b: LvalueRef<Const<S>>) -> i32 {
    let b = b.as_pointer();
    return if ({ a } == { (b.with(|__s| __s.v) as i64) }) {
        5
    } else {
        0
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<S> = Rc::new(RefCell::new(S { v: 6 }));
    let t: Value<S> = Rc::new(RefCell::new(S { v: 4 }));
    assert!((({ S::operator_eq_1(LvalueRef::bind(s.as_pointer()), 6,) }) == 1));
    assert!((({ S::operator_eq_2(LvalueRef::bind(s.as_pointer()), 6_i64,) }) == 2));
    assert!((({ S::operator_eq_3(LvalueRef::bind(s.as_pointer()), 6_f64,) }) == 3));
    assert!((({ S::operator_eq_1(LvalueRef::bind(s.as_pointer()), 7,) }) == 0));
    assert!(
        (({
            S::operator_add(
                LvalueRef::bind(s.as_pointer()),
                LvalueRef::bind(t.as_pointer()),
            )
        }) == 10)
    );
    assert!((({ S::operator_sub(LvalueRef::bind(s.as_pointer()), { (*t.borrow()) },) }) == 2));
    assert!(
        (({
            S::operator_mul_6(
                LvalueRef::bind(s.as_pointer()),
                LvalueRef::bind(t.as_pointer()),
            )
        }) == 24)
    );
    assert!((({ S::operator_mul_7(LvalueRef::bind(s.as_pointer()), 2,) }) == 13));
    assert!(
        (({
            operator_div_0(
                LvalueRef::bind(s.as_pointer()),
                LvalueRef::bind(t.as_pointer()),
            )
        }) == 1)
    );
    assert!((({ operator_div_2({ (*s.borrow()) }, 4,) }) == 2));
    assert!((({ operator_rem_1({ (*s.borrow()) }, { (*t.borrow()) },) }) == 2));
    assert!((({ operator_rem_3(LvalueRef::bind(s.as_pointer()), 4,) }) == 3));
    assert!((({ operator_eq_4(6, { (*s.borrow()) },) }) == 4));
    assert!((({ operator_eq_5(6_i64, LvalueRef::bind(s.as_pointer()),) }) == 5));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
