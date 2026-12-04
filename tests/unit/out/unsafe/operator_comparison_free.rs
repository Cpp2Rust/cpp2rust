extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct S {
    pub v: i32,
}
impl Cpp17EqualityComparableUnsafe for S {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _a: *const S = __lhs;
                operator_eq_0(_a, __rhs)
            }),
        );
    }
    unsafe fn is_equal(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _a: *const S = __lhs;
            operator_eq_0(_a, __rhs)
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for S {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _a: *const S = __lhs;
                operator_ne_1(_a, __rhs)
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _a: *const S = __lhs;
            operator_ne_1(_a, __rhs)
        });
    }
}
impl LessThanComparableUnsafe for S {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _a: *const S = __lhs;
                operator_lt_2(_a, __rhs)
            }),
        );
    }
    unsafe fn is_less(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _a: *const S = __lhs;
            operator_lt_2(_a, __rhs)
        });
    }
}
impl PartiallyOrderedWithUnsafe for S {
    type LessResult = bool;
    unsafe fn less(
        __return: *mut Self::LessResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _a: *const S = __lhs;
                operator_lt_2(_a, __rhs)
            }),
        );
    }
    unsafe fn is_less(__lhs: LvalueRefUnsafe<Const<S>>, __rhs: LvalueRefUnsafe<Const<S>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _a: *const S = __lhs;
            operator_lt_2(_a, __rhs)
        });
    }
    type GreaterResult = bool;
    unsafe fn greater(
        __return: *mut Self::GreaterResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _a: *const S = __lhs;
                operator_gt_3(_a, __rhs)
            }),
        );
    }
    unsafe fn is_greater(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _a: *const S = __lhs;
            operator_gt_3(_a, __rhs)
        });
    }
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut Self::LessEqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _a: *const S = __lhs;
                operator_le_4(_a, __rhs)
            }),
        );
    }
    unsafe fn is_less_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _a: *const S = __lhs;
            operator_le_4(_a, __rhs)
        });
    }
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut Self::GreaterEqualResult,
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        __return.write(
            (unsafe {
                let _a: *const S = __lhs;
                operator_ge_5(_a, __rhs)
            }),
        );
    }
    unsafe fn is_greater_equal(
        __lhs: LvalueRefUnsafe<Const<S>>,
        __rhs: LvalueRefUnsafe<Const<S>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const S);
        let __rhs = (__rhs.as_ptr() as *const S);
        return (unsafe {
            let _a: *const S = __lhs;
            operator_ge_5(_a, __rhs)
        });
    }
}
pub unsafe fn operator_eq_0(a: *const S, b: *const S) -> bool {
    return (((*a).v) == ((*b).v));
}
pub unsafe fn operator_ne_1(a: *const S, b: *const S) -> bool {
    return (((*a).v) != ((*b).v));
}
pub unsafe fn operator_lt_2(a: *const S, b: *const S) -> bool {
    return (((*a).v) < ((*b).v));
}
pub unsafe fn operator_gt_3(a: *const S, b: *const S) -> bool {
    return (((*a).v) > ((*b).v));
}
pub unsafe fn operator_le_4(a: *const S, b: *const S) -> bool {
    return (((*a).v) <= ((*b).v));
}
pub unsafe fn operator_ge_5(a: *const S, b: *const S) -> bool {
    return (((*a).v) >= ((*b).v));
}
pub unsafe fn operator_lt_6(a: *const S, mut b: i32) -> bool {
    return (((*a).v) < (b));
}
pub unsafe fn operator_lt_7(mut a: i32, b: *const S) -> bool {
    return ((a) < ((*b).v));
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
    ConversionsUnsafe,
)]
#[conversions(copy, move)]
pub struct V {
    pub v: i32,
}
impl Cpp17EqualityComparableUnsafe for V {
    type EqualResult = bool;
    unsafe fn equal(
        __return: *mut Self::EqualResult,
        __lhs: LvalueRefUnsafe<Const<V>>,
        __rhs: LvalueRefUnsafe<Const<V>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const V);
        let __rhs = (__rhs.as_ptr() as *const V);
        __return.write(
            (unsafe {
                let _a: V = (*__lhs);
                operator_eq_8(_a, (*__rhs))
            }),
        );
    }
    unsafe fn is_equal(__lhs: LvalueRefUnsafe<Const<V>>, __rhs: LvalueRefUnsafe<Const<V>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const V);
        let __rhs = (__rhs.as_ptr() as *const V);
        return (unsafe {
            let _a: V = (*__lhs);
            operator_eq_8(_a, (*__rhs))
        });
    }
}
impl WeaklyEqualityComparableWithUnsafe for V {
    type NotEqualResult = bool;
    unsafe fn not_equal(
        __return: *mut Self::NotEqualResult,
        __lhs: LvalueRefUnsafe<Const<V>>,
        __rhs: LvalueRefUnsafe<Const<V>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const V);
        let __rhs = (__rhs.as_ptr() as *const V);
        __return.write(
            (unsafe {
                let _a: V = (*__lhs);
                operator_ne_9(_a, (*__rhs))
            }),
        );
    }
    unsafe fn is_not_equal(
        __lhs: LvalueRefUnsafe<Const<V>>,
        __rhs: LvalueRefUnsafe<Const<V>>,
    ) -> bool {
        let __lhs = (__lhs.as_ptr() as *const V);
        let __rhs = (__rhs.as_ptr() as *const V);
        return (unsafe {
            let _a: V = (*__lhs);
            operator_ne_9(_a, (*__rhs))
        });
    }
}
impl LessThanComparableUnsafe for V {
    type Result = bool;
    unsafe fn less(
        __return: *mut Self::Result,
        __lhs: LvalueRefUnsafe<Const<V>>,
        __rhs: LvalueRefUnsafe<Const<V>>,
    ) {
        let __lhs = (__lhs.as_ptr() as *const V);
        let __rhs = (__rhs.as_ptr() as *const V);
        __return.write(
            (unsafe {
                let _a: V = (*__lhs);
                operator_lt_10(_a, (*__rhs))
            }),
        );
    }
    unsafe fn is_less(__lhs: LvalueRefUnsafe<Const<V>>, __rhs: LvalueRefUnsafe<Const<V>>) -> bool {
        let __lhs = (__lhs.as_ptr() as *const V);
        let __rhs = (__rhs.as_ptr() as *const V);
        return (unsafe {
            let _a: V = (*__lhs);
            operator_lt_10(_a, (*__rhs))
        });
    }
}
pub unsafe fn operator_eq_8(mut a: V, mut b: V) -> bool {
    return ((a.v) == (b.v));
}
pub unsafe fn operator_ne_9(mut a: V, mut b: V) -> bool {
    return ((a.v) != (b.v));
}
pub unsafe fn operator_lt_10(mut a: V, mut b: V) -> bool {
    return ((a.v) < (b.v));
}
pub unsafe fn operator_gt_11(mut a: V, mut b: V) -> bool {
    return ((a.v) > (b.v));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut x: V = V { v: 1 };
    let mut y: V = V { v: 2 };
    let mut z: V = V { v: 1 };
    assert!(
        (unsafe {
            let _a: V = x;
            operator_eq_8(_a, z)
        })
    );
    assert!(
        (unsafe {
            let _a: V = x;
            operator_ne_9(_a, y)
        })
    );
    assert!(
        (unsafe {
            let _a: V = x;
            operator_lt_10(_a, y)
        })
    );
    assert!(
        (unsafe {
            let _a: V = y;
            operator_gt_11(_a, x)
        })
    );
    assert!(
        !(unsafe {
            let _a: V = y;
            operator_lt_10(_a, x)
        })
    );
    let mut a: S = S { v: 1 };
    let mut b: S = S { v: 2 };
    let mut c: S = S { v: 1 };
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_eq_0(_a, &c)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_ne_1(_a, &b)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_lt_2(_a, &b)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &b;
            operator_gt_3(_a, &a)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_le_4(_a, &c)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_ge_5(_a, &c)
        })
    );
    assert!(
        !(unsafe {
            let _a: *const S = &b;
            operator_lt_2(_a, &a)
        })
    );
    assert!(
        (unsafe {
            let _a: *const S = &a;
            operator_lt_6(_a, 5)
        })
    );
    assert!((unsafe { operator_lt_7(0, &a,) }));
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
