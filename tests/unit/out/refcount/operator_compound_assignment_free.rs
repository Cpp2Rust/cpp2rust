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
        (LvalueRef::bind(({ operator_mul_assign_0((__lhs).clone(), (__rhs).clone()) })))
    },
    division_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(({ operator_div_assign_1((__lhs).clone(), (__rhs).clone()) })))
    },
    remainder_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(({ operator_rem_assign_2((__lhs).clone(), (__rhs).clone()) })))
    },
    addition_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(({ operator_add_assign_3((__lhs).clone(), (__rhs).clone()) })))
    },
    subtraction_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(({ operator_sub_assign_4((__lhs).clone(), (__rhs).clone()) })))
    },
    bitwise_and_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(({ operator_bitand_assign_5((__lhs).clone(), (__rhs).clone()) })))
    },
    bitwise_xor_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(({ operator_bitxor_assign_6((__lhs).clone(), (__rhs).clone()) })))
    },
    bitwise_or_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(({ operator_bitor_assign_7((__lhs).clone(), (__rhs).clone()) })))
    },
);
operators!(
    S,
    i32,
    left_shift_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(({ operator_shl_assign_8((__lhs).clone(), { (__rhs.read()) }) })))
    },
    right_shift_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(({ operator_shr_assign_9((__lhs).clone(), { (__rhs.read()) }) })))
    },
);
pub fn operator_add_assign_3(a: Ptr<S>, b: Ptr<S>) -> Ptr<S> {
    field!(a, v).write({ (a.with(|__s| __s.v)).wrapping_add({ b.with(|__s| __s.v) }) });
    return (a).clone();
}
pub fn operator_sub_assign_4(a: Ptr<S>, b: Ptr<S>) -> Ptr<S> {
    field!(a, v).write({ (a.with(|__s| __s.v)).wrapping_sub({ b.with(|__s| __s.v) }) });
    return (a).clone();
}
pub fn operator_mul_assign_0(a: Ptr<S>, b: Ptr<S>) -> Ptr<S> {
    field!(a, v).write({ (a.with(|__s| __s.v)).wrapping_mul({ b.with(|__s| __s.v) }) });
    return (a).clone();
}
pub fn operator_div_assign_1(a: Ptr<S>, b: Ptr<S>) -> Ptr<S> {
    field!(a, v).write({ (a.with(|__s| __s.v)).wrapping_div({ b.with(|__s| __s.v) }) });
    return (a).clone();
}
pub fn operator_rem_assign_2(a: Ptr<S>, b: Ptr<S>) -> Ptr<S> {
    field!(a, v).write({ (a.with(|__s| __s.v)).wrapping_rem({ b.with(|__s| __s.v) }) });
    return (a).clone();
}
pub fn operator_bitand_assign_5(a: Ptr<S>, b: Ptr<S>) -> Ptr<S> {
    {
        let __rhs = { b.with(|__s| __s.v) };
        field!(a, v).with_mut(|__v| *__v = *__v & __rhs)
    };
    return (a).clone();
}
pub fn operator_bitor_assign_7(a: Ptr<S>, b: Ptr<S>) -> Ptr<S> {
    {
        let __rhs = { b.with(|__s| __s.v) };
        field!(a, v).with_mut(|__v| *__v = *__v | __rhs)
    };
    return (a).clone();
}
pub fn operator_bitxor_assign_6(a: Ptr<S>, b: Ptr<S>) -> Ptr<S> {
    {
        let __rhs = { b.with(|__s| __s.v) };
        field!(a, v).with_mut(|__v| *__v = *__v ^ __rhs)
    };
    return (a).clone();
}
pub fn operator_shl_assign_8(a: Ptr<S>, mut n: i32) -> Ptr<S> {
    {
        field!(a, v).with_mut(|__v| *__v = *__v << { n })
    };
    return (a).clone();
}
pub fn operator_shr_assign_9(a: Ptr<S>, mut n: i32) -> Ptr<S> {
    {
        field!(a, v).with_mut(|__v| *__v = *__v >> { n })
    };
    return (a).clone();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 6_u32 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 4_u32 }));
    operator_add_assign_3(a.as_pointer(), b.as_pointer());
    assert!(({ { (*a.borrow()).v } } == 10_u32));
    operator_sub_assign_4(a.as_pointer(), b.as_pointer());
    assert!(({ { (*a.borrow()).v } } == 6_u32));
    operator_mul_assign_0(a.as_pointer(), b.as_pointer());
    assert!(({ { (*a.borrow()).v } } == 24_u32));
    operator_div_assign_1(a.as_pointer(), b.as_pointer());
    assert!(({ { (*a.borrow()).v } } == 6_u32));
    operator_rem_assign_2(a.as_pointer(), b.as_pointer());
    assert!(({ { (*a.borrow()).v } } == 2_u32));
    operator_bitor_assign_7(a.as_pointer(), b.as_pointer());
    assert!(({ { (*a.borrow()).v } } == 6_u32));
    operator_bitand_assign_5(a.as_pointer(), b.as_pointer());
    assert!(({ { (*a.borrow()).v } } == 4_u32));
    operator_bitxor_assign_6(a.as_pointer(), b.as_pointer());
    assert!(({ { (*a.borrow()).v } } == 0_u32));
    (*a.borrow_mut()).v = 3_u32;
    operator_shl_assign_8(a.as_pointer(), 2);
    assert!(({ { (*a.borrow()).v } } == 12_u32));
    operator_shr_assign_9(a.as_pointer(), 1);
    assert!(({ { (*a.borrow()).v } } == 6_u32));
    operator_add_assign_3(
        ({ operator_add_assign_3(a.as_pointer(), b.as_pointer()) }),
        b.as_pointer(),
    );
    assert!(({ { (*a.borrow()).v } } == 14_u32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
