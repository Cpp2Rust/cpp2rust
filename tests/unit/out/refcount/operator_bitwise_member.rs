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
    pub v: u32,
}
impl S {
    pub fn operator_bitnot(this: LvalueRef<Const<Self>>) -> S {
        let this = this.as_pointer();
        return S {
            v: !this.with(|__s| __s.v),
        };
    }
    pub fn operator_bitand(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } & { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_bitor(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } | { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_bitxor(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<S>>) -> S {
        let this = this.as_pointer();
        let o = o.as_pointer();
        return S {
            v: ({ this.with(|__s| __s.v) } ^ { o.with(|__s| __s.v) }),
        };
    }
    pub fn operator_shl(this: LvalueRef<Const<Self>>, mut n: i32) -> S {
        let this = this.as_pointer();
        return S {
            v: (this.with(|__s| __s.v) << n),
        };
    }
    pub fn operator_shr(this: LvalueRef<Const<Self>>, mut n: i32) -> S {
        let this = this.as_pointer();
        return S {
            v: (this.with(|__s| __s.v) >> n),
        };
    }
}
operators!(
    S,
    bitwise_not = |__return, __lhs| -> S {
        __return.write(({ S::operator_bitnot(LvalueRef::bind((__lhs).clone())) }));
    },
    bitwise_and = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                S::operator_bitand(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        );
    },
    bitwise_xor = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                S::operator_bitxor(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        );
    },
    bitwise_or = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                S::operator_bitor(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        );
    },
);
operators!(
    S,
    i32,
    left_shift = |__return, __lhs, __rhs| -> S {
        __return.write(({ S::operator_shl(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
    right_shift = |__return, __lhs, __rhs| -> S {
        __return.write(({ S::operator_shr(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 12_u32 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 10_u32 }));
    assert!(({ ({ S::operator_bitnot(LvalueRef::bind(a.as_pointer()),) }).v } == !12_u32));
    assert!(
        ({
            ({
                S::operator_bitand(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
            .v
        } == 8_u32)
    );
    assert!(
        ({
            ({
                S::operator_bitor(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
            .v
        } == 14_u32)
    );
    assert!(
        ({
            ({
                S::operator_bitxor(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
            .v
        } == 6_u32)
    );
    assert!(({ ({ S::operator_shl(LvalueRef::bind(a.as_pointer()), 2,) }).v } == 48_u32));
    assert!(({ ({ S::operator_shr(LvalueRef::bind(a.as_pointer()), 2,) }).v } == 3_u32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
