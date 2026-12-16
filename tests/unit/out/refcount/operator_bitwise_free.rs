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
operators!(
    S,
    bitwise_not = |__return, __lhs| -> S {
        __return.write(({ operator_bitnot_0(LvalueRef::bind((__lhs).clone())) }));
    },
    bitwise_and = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                operator_bitand_1(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        );
    },
    bitwise_xor = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                operator_bitxor_2(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            }),
        );
    },
    bitwise_or = |__return, __lhs, __rhs| -> S {
        __return.write(
            ({
                operator_bitor_3(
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
        __return.write(({ operator_shl_4(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
    right_shift = |__return, __lhs, __rhs| -> S {
        __return.write(({ operator_shr_5(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }));
    },
);
pub fn operator_bitnot_0(a: LvalueRef<Const<S>>) -> S {
    let a = a.as_pointer();
    return S {
        v: !a.with(|__s| __s.v),
    };
}
pub fn operator_bitand_1(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return S {
        v: ({ a.with(|__s| __s.v) } & { b.with(|__s| __s.v) }),
    };
}
pub fn operator_bitor_3(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return S {
        v: ({ a.with(|__s| __s.v) } | { b.with(|__s| __s.v) }),
    };
}
pub fn operator_bitxor_2(a: LvalueRef<Const<S>>, b: LvalueRef<Const<S>>) -> S {
    let a = a.as_pointer();
    let b = b.as_pointer();
    return S {
        v: ({ a.with(|__s| __s.v) } ^ { b.with(|__s| __s.v) }),
    };
}
pub fn operator_shl_4(a: LvalueRef<Const<S>>, mut n: i32) -> S {
    let a = a.as_pointer();
    return S {
        v: ({ a.with(|__s| __s.v) } << { n }),
    };
}
pub fn operator_shr_5(a: LvalueRef<Const<S>>, mut n: i32) -> S {
    let a = a.as_pointer();
    return S {
        v: ({ a.with(|__s| __s.v) } >> { n }),
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 12_u32 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 10_u32 }));
    assert!(({ ({ operator_bitnot_0(LvalueRef::bind(a.as_pointer()),) }).v } == !12_u32));
    assert!(
        ({
            ({
                operator_bitand_1(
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
                operator_bitor_3(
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
                operator_bitxor_2(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
            .v
        } == 6_u32)
    );
    assert!(({ ({ operator_shl_4(LvalueRef::bind(a.as_pointer()), 2,) }).v } == 48_u32));
    assert!(({ ({ operator_shr_5(LvalueRef::bind(a.as_pointer()), 2,) }).v } == 3_u32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
