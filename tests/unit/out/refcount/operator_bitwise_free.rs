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
        __return.write(({ operator_bitnot_0((__lhs).clone()) }));
    },
    bitwise_and = |__return, __lhs, __rhs| -> S {
        __return.write(({ operator_bitand_1((__lhs).clone(), (__rhs).clone()) }));
    },
    bitwise_xor = |__return, __lhs, __rhs| -> S {
        __return.write(({ operator_bitxor_2((__lhs).clone(), (__rhs).clone()) }));
    },
    bitwise_or = |__return, __lhs, __rhs| -> S {
        __return.write(({ operator_bitor_3((__lhs).clone(), (__rhs).clone()) }));
    },
);
operators!(
    S,
    i32,
    left_shift = |__return, __lhs, __rhs| -> S {
        __return.write(({ operator_shl_4((__lhs).clone(), (__rhs.read())) }));
    },
    right_shift = |__return, __lhs, __rhs| -> S {
        __return.write(({ operator_shr_5((__lhs).clone(), (__rhs.read())) }));
    },
);
pub fn operator_bitnot_0(a: Ptr<S>) -> S {
    return S {
        v: !a.with(|__s| __s.v),
    };
}
pub fn operator_bitand_1(a: Ptr<S>, b: Ptr<S>) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } & { b.with(|__s| __s.v) }),
    };
}
pub fn operator_bitor_3(a: Ptr<S>, b: Ptr<S>) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } | { b.with(|__s| __s.v) }),
    };
}
pub fn operator_bitxor_2(a: Ptr<S>, b: Ptr<S>) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } ^ { b.with(|__s| __s.v) }),
    };
}
pub fn operator_shl_4(a: Ptr<S>, mut n: i32) -> S {
    return S {
        v: ({ a.with(|__s| __s.v) } << { n }),
    };
}
pub fn operator_shr_5(a: Ptr<S>, mut n: i32) -> S {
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
    {
        temporary!(__tmp_0: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(__tmp_0 = Rc::new(RefCell::new(({ operator_bitnot_0(a.as_pointer(),) }))))
                .with(|__s| __s.v)
                == !12_u32)
        )
    };
    {
        temporary!(__tmp_1: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_1 = Rc::new(RefCell::new(
                    ({ operator_bitand_1(a.as_pointer(), b.as_pointer(),) })
                ))
            )
            .with(|__s| __s.v)
                == 8_u32)
        )
    };
    {
        temporary!(__tmp_2: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_2 = Rc::new(RefCell::new(
                    ({ operator_bitor_3(a.as_pointer(), b.as_pointer(),) })
                ))
            )
            .with(|__s| __s.v)
                == 14_u32)
        )
    };
    {
        temporary!(__tmp_3: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(
                __tmp_3 = Rc::new(RefCell::new(
                    ({ operator_bitxor_2(a.as_pointer(), b.as_pointer(),) })
                ))
            )
            .with(|__s| __s.v)
                == 6_u32)
        )
    };
    {
        temporary!(__tmp_4: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(__tmp_4 = Rc::new(RefCell::new(({ operator_shl_4(a.as_pointer(), 2,) }))))
                .with(|__s| __s.v)
                == 48_u32)
        )
    };
    {
        temporary!(__tmp_5: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (temporary!(__tmp_5 = Rc::new(RefCell::new(({ operator_shr_5(a.as_pointer(), 2,) }))))
                .with(|__s| __s.v)
                == 3_u32)
        )
    };
    return 0;
}
pub fn __cpp2rust_init_globals() {}
