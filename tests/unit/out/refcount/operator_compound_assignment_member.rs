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
    pub fn operator_assign_1(this: LvalueRef<Self>, mut n: u32) -> Ptr<S> {
        let this = this.as_pointer();
        field!(this, v).write(n);
        return (this).clone();
    }
    pub fn operator_add_assign(this: LvalueRef<Self>, o: Ptr<S>) -> Ptr<S> {
        let this = this.as_pointer();
        field!(this, v).write({ (this.with(|__s| __s.v)).wrapping_add(o.with(|__s| __s.v)) });
        return (this).clone();
    }
    pub fn operator_sub_assign(this: LvalueRef<Self>, o: Ptr<S>) -> Ptr<S> {
        let this = this.as_pointer();
        field!(this, v).write({ (this.with(|__s| __s.v)).wrapping_sub(o.with(|__s| __s.v)) });
        return (this).clone();
    }
    pub fn operator_mul_assign(this: LvalueRef<Self>, o: Ptr<S>) -> Ptr<S> {
        let this = this.as_pointer();
        field!(this, v).write({ (this.with(|__s| __s.v)).wrapping_mul(o.with(|__s| __s.v)) });
        return (this).clone();
    }
    pub fn operator_div_assign(this: LvalueRef<Self>, o: Ptr<S>) -> Ptr<S> {
        let this = this.as_pointer();
        field!(this, v).write({ (this.with(|__s| __s.v)).wrapping_div(o.with(|__s| __s.v)) });
        return (this).clone();
    }
    pub fn operator_rem_assign(this: LvalueRef<Self>, o: Ptr<S>) -> Ptr<S> {
        let this = this.as_pointer();
        field!(this, v).write({ (this.with(|__s| __s.v)).wrapping_rem(o.with(|__s| __s.v)) });
        return (this).clone();
    }
    pub fn operator_bitand_assign(this: LvalueRef<Self>, o: Ptr<S>) -> Ptr<S> {
        let this = this.as_pointer();
        {
            let __rhs = o.with(|__s| __s.v);
            field!(this, v).with_mut(|__v| *__v = *__v & __rhs)
        };
        return (this).clone();
    }
    pub fn operator_bitor_assign(this: LvalueRef<Self>, o: Ptr<S>) -> Ptr<S> {
        let this = this.as_pointer();
        {
            let __rhs = o.with(|__s| __s.v);
            field!(this, v).with_mut(|__v| *__v = *__v | __rhs)
        };
        return (this).clone();
    }
    pub fn operator_bitxor_assign(this: LvalueRef<Self>, o: Ptr<S>) -> Ptr<S> {
        let this = this.as_pointer();
        {
            let __rhs = o.with(|__s| __s.v);
            field!(this, v).with_mut(|__v| *__v = *__v ^ __rhs)
        };
        return (this).clone();
    }
    pub fn operator_shl_assign(this: LvalueRef<Self>, mut n: i32) -> Ptr<S> {
        let this = this.as_pointer();
        {
            field!(this, v).with_mut(|__v| *__v = *__v << n)
        };
        return (this).clone();
    }
    pub fn operator_shr_assign(this: LvalueRef<Self>, mut n: i32) -> Ptr<S> {
        let this = this.as_pointer();
        {
            field!(this, v).with_mut(|__v| *__v = *__v >> n)
        };
        return (this).clone();
    }
}
operators!(
    S,
    multiplication_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({ S::operator_mul_assign(LvalueRef::bind((__lhs).clone()), (__rhs).clone()) }),
        ))
    },
    division_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({ S::operator_div_assign(LvalueRef::bind((__lhs).clone()), (__rhs).clone()) }),
        ))
    },
    remainder_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({ S::operator_rem_assign(LvalueRef::bind((__lhs).clone()), (__rhs).clone()) }),
        ))
    },
    addition_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({ S::operator_add_assign(LvalueRef::bind((__lhs).clone()), (__rhs).clone()) }),
        ))
    },
    subtraction_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({ S::operator_sub_assign(LvalueRef::bind((__lhs).clone()), (__rhs).clone()) }),
        ))
    },
    bitwise_and_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({ S::operator_bitand_assign(LvalueRef::bind((__lhs).clone()), (__rhs).clone()) }),
        ))
    },
    bitwise_xor_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({ S::operator_bitxor_assign(LvalueRef::bind((__lhs).clone()), (__rhs).clone()) }),
        ))
    },
    bitwise_or_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({ S::operator_bitor_assign(LvalueRef::bind((__lhs).clone()), (__rhs).clone()) }),
        ))
    },
);
operators!(
    S,
    i32,
    left_shift_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({ S::operator_shl_assign(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }),
        ))
    },
    right_shift_assignment = |__lhs, __rhs| -> LvalueRef<S> {
        (LvalueRef::bind(
            ({ S::operator_shr_assign(LvalueRef::bind((__lhs).clone()), (__rhs.read())) }),
        ))
    },
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<S> = Rc::new(RefCell::new(S { v: 6_u32 }));
    let b: Value<S> = Rc::new(RefCell::new(S { v: 4_u32 }));
    S::operator_add_assign(LvalueRef::bind(a.as_pointer()), b.as_pointer());
    assert!(({ (*a.borrow()).v } == 10_u32));
    S::operator_sub_assign(LvalueRef::bind(a.as_pointer()), b.as_pointer());
    assert!(({ (*a.borrow()).v } == 6_u32));
    S::operator_mul_assign(LvalueRef::bind(a.as_pointer()), b.as_pointer());
    assert!(({ (*a.borrow()).v } == 24_u32));
    S::operator_div_assign(LvalueRef::bind(a.as_pointer()), b.as_pointer());
    assert!(({ (*a.borrow()).v } == 6_u32));
    S::operator_rem_assign(LvalueRef::bind(a.as_pointer()), b.as_pointer());
    assert!(({ (*a.borrow()).v } == 2_u32));
    S::operator_bitor_assign(LvalueRef::bind(a.as_pointer()), b.as_pointer());
    assert!(({ (*a.borrow()).v } == 6_u32));
    S::operator_bitand_assign(LvalueRef::bind(a.as_pointer()), b.as_pointer());
    assert!(({ (*a.borrow()).v } == 4_u32));
    S::operator_bitxor_assign(LvalueRef::bind(a.as_pointer()), b.as_pointer());
    assert!(({ (*a.borrow()).v } == 0_u32));
    S::operator_assign_1(LvalueRef::bind(a.as_pointer()), 3_u32);
    assert!(({ (*a.borrow()).v } == 3_u32));
    S::operator_shl_assign(LvalueRef::bind(a.as_pointer()), 2);
    assert!(({ (*a.borrow()).v } == 12_u32));
    S::operator_shr_assign(LvalueRef::bind(a.as_pointer()), 1);
    assert!(({ (*a.borrow()).v } == 6_u32));
    S::operator_add_assign(
        LvalueRef::bind(
            ({ S::operator_add_assign(LvalueRef::bind(a.as_pointer()), b.as_pointer()) }),
        ),
        b.as_pointer(),
    );
    assert!(({ (*a.borrow()).v } == 14_u32));
    let mut c: S = S { v: 0_u32 };
    c = (*({ S::operator_assign_1(LvalueRef::bind(a.as_pointer()), 1_u32) })
        .upgrade()
        .deref());
    assert!(({ (*a.borrow()).v } == 1_u32));
    assert!((c.v == 1_u32));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
