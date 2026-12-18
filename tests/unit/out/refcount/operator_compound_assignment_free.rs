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
    multiplication_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({
                operator_mul_assign_0(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            })
            .as_pointer(),
        ))
    },
    division_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({
                operator_div_assign_1(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            })
            .as_pointer(),
        ))
    },
    remainder_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({
                operator_rem_assign_2(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            })
            .as_pointer(),
        ))
    },
    addition_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({
                operator_add_assign_3(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            })
            .as_pointer(),
        ))
    },
    subtraction_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({
                operator_sub_assign_4(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            })
            .as_pointer(),
        ))
    },
    bitwise_and_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({
                operator_bitand_assign_5(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            })
            .as_pointer(),
        ))
    },
    bitwise_xor_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({
                operator_bitxor_assign_6(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            })
            .as_pointer(),
        ))
    },
    bitwise_or_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({
                operator_bitor_assign_7(
                    LvalueRef::bind((__lhs).clone()),
                    LvalueRef::bind((__rhs).clone()),
                )
            })
            .as_pointer(),
        ))
    },
);
operators!(
    S,
    i32,
    left_shift_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({ operator_shl_assign_8(LvalueRef::bind((__lhs).clone()), (__rhs.read())) })
                .as_pointer(),
        ))
    },
    right_shift_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({ operator_shr_assign_9(LvalueRef::bind((__lhs).clone()), (__rhs.read())) })
                .as_pointer(),
        ))
    },
);
pub fn operator_add_assign_3(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = a.as_pointer();
    let b = b.as_pointer();
    field!(a, v).write({ (a.with(|__s| __s.v)).wrapping_add(b.with(|__s| __s.v)) });
    return LvalueRef::bind((a).clone());
}
pub fn operator_sub_assign_4(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = a.as_pointer();
    let b = b.as_pointer();
    field!(a, v).write({ (a.with(|__s| __s.v)).wrapping_sub(b.with(|__s| __s.v)) });
    return LvalueRef::bind((a).clone());
}
pub fn operator_mul_assign_0(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = a.as_pointer();
    let b = b.as_pointer();
    field!(a, v).write({ (a.with(|__s| __s.v)).wrapping_mul(b.with(|__s| __s.v)) });
    return LvalueRef::bind((a).clone());
}
pub fn operator_div_assign_1(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = a.as_pointer();
    let b = b.as_pointer();
    field!(a, v).write({ (a.with(|__s| __s.v)).wrapping_div(b.with(|__s| __s.v)) });
    return LvalueRef::bind((a).clone());
}
pub fn operator_rem_assign_2(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = a.as_pointer();
    let b = b.as_pointer();
    field!(a, v).write({ (a.with(|__s| __s.v)).wrapping_rem(b.with(|__s| __s.v)) });
    return LvalueRef::bind((a).clone());
}
pub fn operator_bitand_assign_5(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        let __rhs = b.with(|__s| __s.v);
        field!(a, v).with_mut(|__v| *__v = *__v & __rhs)
    };
    return LvalueRef::bind((a).clone());
}
pub fn operator_bitor_assign_7(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        let __rhs = b.with(|__s| __s.v);
        field!(a, v).with_mut(|__v| *__v = *__v | __rhs)
    };
    return LvalueRef::bind((a).clone());
}
pub fn operator_bitxor_assign_6(a: LvalueRef<S>, b: LvalueRef<Const<S>>) -> LvalueRef<S> {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        let __rhs = b.with(|__s| __s.v);
        field!(a, v).with_mut(|__v| *__v = *__v ^ __rhs)
    };
    return LvalueRef::bind((a).clone());
}
pub fn operator_shl_assign_8(a: LvalueRef<S>, mut n: i32) -> LvalueRef<S> {
    let a = a.as_pointer();
    {
        field!(a, v).with_mut(|__v| *__v = *__v << n)
    };
    return LvalueRef::bind((a).clone());
}
pub fn operator_shr_assign_9(a: LvalueRef<S>, mut n: i32) -> LvalueRef<S> {
    let a = a.as_pointer();
    {
        field!(a, v).with_mut(|__v| *__v = *__v >> n)
    };
    return LvalueRef::bind((a).clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 6_u32 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 4_u32 }));
    operator_add_assign_3(
        LvalueRef::bind(a.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    );
    assert!(({ (*a.borrow()).v } == 10_u32));
    operator_sub_assign_4(
        LvalueRef::bind(a.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    );
    assert!(({ (*a.borrow()).v } == 6_u32));
    operator_mul_assign_0(
        LvalueRef::bind(a.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    );
    assert!(({ (*a.borrow()).v } == 24_u32));
    operator_div_assign_1(
        LvalueRef::bind(a.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    );
    assert!(({ (*a.borrow()).v } == 6_u32));
    operator_rem_assign_2(
        LvalueRef::bind(a.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    );
    assert!(({ (*a.borrow()).v } == 2_u32));
    operator_bitor_assign_7(
        LvalueRef::bind(a.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    );
    assert!(({ (*a.borrow()).v } == 6_u32));
    operator_bitand_assign_5(
        LvalueRef::bind(a.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    );
    assert!(({ (*a.borrow()).v } == 4_u32));
    operator_bitxor_assign_6(
        LvalueRef::bind(a.as_pointer()),
        LvalueRef::bind(b.as_pointer()),
    );
    assert!(({ (*a.borrow()).v } == 0_u32));
    (*a.borrow_mut()).v = 3_u32;
    operator_shl_assign_8(LvalueRef::bind(a.as_pointer()), 2);
    assert!(({ (*a.borrow()).v } == 12_u32));
    operator_shr_assign_9(LvalueRef::bind(a.as_pointer()), 1);
    assert!(({ (*a.borrow()).v } == 6_u32));
    operator_add_assign_3(
        LvalueRef::bind(
            (({
                operator_add_assign_3(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
            .as_pointer()),
        ),
        LvalueRef::bind(b.as_pointer()),
    );
    assert!(({ (*a.borrow()).v } == 14_u32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
